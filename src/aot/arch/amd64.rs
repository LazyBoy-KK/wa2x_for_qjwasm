use core::mem::size_of;
use alloc::vec::Vec;
use alloc::borrow::ToOwned;

use crate::aot::native::*;
use crate::aot::AOTReloc;
use crate::aot::RelocationSnafu;
use crate::Error;

asm_bytes! {
reloc, u8,
{
    "mov rax, 0x123456789abcdef",
    "jmp rax"
},
}

const PLT_ITEM_SIZE: usize = 12;

/// Direct 64 bit
const R_X86_64_64: u32 = 1;
/// PC relative 32 bit signed
const R_X86_64_PC32: u32 = 2;
/// 32 bit PLT address
const R_X86_64_PLT32: u32 = 4;
/// Direct 32 bit zero extended
const R_X86_64_32: u32 = 10;
/// Direct 32 bit sign extended
const R_X86_64_32S: u32 = 11;

#[cfg(test)]
#[test]
fn print_reloc_asm_bytes() {
    assert_eq!(get_reloc_slice().len(), PLT_ITEM_SIZE);
}

macros::register_function! {
    SYMBOL_MAP = [
        aot_set_exception_with_id,
        aot_enlarge_memory,
        aot_check_app_addr_and_convert,
        aot_call_indirect,
        memset,
        memmove,
        memcpy
    ]
}

pub struct Amd64Reloc {
    plt_asm_bytes: &'static [u8],
    symbol_maps: Vec<usize>,
}

impl Amd64Reloc {
    pub fn new() -> Self {
        let plt_asm_bytes = get_reloc_slice();
        Amd64Reloc {
            plt_asm_bytes,
            symbol_maps: get_symbol_map(),
        }
    }
}

impl AOTReloc for Amd64Reloc {
    fn plt_table_size(&self) -> usize {
        PLT_ITEM_SIZE * SYMBOL_MAP.len()
    }
    fn init_plt_table(&self, mut plt: &mut [u8]) -> crate::aot::Result<()> {
        for i in 0..SYMBOL_MAP.len() {
            let (item, remain) = plt.split_at_mut(PLT_ITEM_SIZE);
            plt = remain;
            let addr_bytes = self.symbol_maps[i].to_le_bytes();
            item[0] = self.plt_asm_bytes[0];
            item[1] = self.plt_asm_bytes[0];
            item[2..10].copy_from_slice(&addr_bytes);
            item[10] = self.plt_asm_bytes[10];
            item[11] = self.plt_asm_bytes[11];
        }
        Ok(())
    }
    fn apply_relocation(
        &self,
        code: &mut [u8],
        reloc: &crate::aot::AOTRelocation,
        addr: crate::aot::RelocTargetAddr,
        symbol: &str,
    ) -> crate::aot::Result<()> {
        check!(
            {
                let size = if reloc.relocation_type == R_X86_64_64 {
                    size_of::<usize>()
                } else {
                    size_of::<u32>()
                };
                reloc.offset + size <= code.len()
            },
            RelocationSnafu {
                msg: "relocation offset is invalid",
                symbol: symbol.to_owned()
            }
        );
        check!(
            matches!(addr, crate::RelocTargetAddr::AotSym(_))
                || reloc.relocation_type == R_X86_64_PLT32,
            RelocationSnafu {
                msg: "relocation type is invalid",
                symbol: symbol.to_owned()
            }
        );
        let address = match addr {
            crate::RelocTargetAddr::AotSym(addr) => addr,
            crate::RelocTargetAddr::NativeSym(idx) => self.symbol_maps[idx],
        };
        match reloc.relocation_type {
            R_X86_64_64 => {
                //panic!("unspported");
                // S + A
                let val = address.overflowing_add_signed(reloc.addend).0;
                unsafe {
                    let ptr = code.as_mut_ptr().offset(reloc.offset as isize) as *mut usize;
                    // FIXME: bug in wamr?
                    check!(
                        ptr.read() == 0,
                        RelocationSnafu {
                            msg: "relocation type is invalid",
                            symbol: symbol.to_owned()
                        }
                    );
                    ptr.write_unaligned(val);
                }
                Ok(())
            }
            R_X86_64_PC32 => {
                // S + A - P -> i32
                let val = address
                    .overflowing_add_signed(reloc.addend)
                    .0
                    .overflowing_sub(code.as_ptr() as usize + reloc.offset)
                    .0 as isize;
                check!(
                    val <= i32::MAX as isize && val >= i32::MIN as isize,
                    RelocationSnafu {
                        msg: "address offset overflow in relocation R_X86_64_PC32",
                        symbol: symbol.to_owned()
                    }
                );
                unsafe {
                    let ptr = code.as_mut_ptr().offset(reloc.offset as isize) as *mut i32;
                    ptr.write_unaligned(val as i32);
                }
                Ok(())
            }
            R_X86_64_32 => {
                //panic!("unspported");
                // S + A -> u32
                let val = address.overflowing_add_signed(reloc.addend).0;
                /*check!(
                    val < u32::MAX as usize,
                    RelocationSnafu {
                        msg: "address offset overflow in relocation R_X86_64_32",
                        symbol: symbol.to_owned()
                    }
                );*/
                unsafe {
                    let ptr = code.as_mut_ptr().offset(reloc.offset as isize) as *mut u32;
                    ptr.write_unaligned(val as u32);
                }
                Ok(())
            }
            R_X86_64_32S => {
                //panic!("unspported");
                // S + A -> i32
                let val = address.overflowing_add_signed(reloc.addend).0 as isize;
                /*check!(
                    val <= i32::MAX as isize && val >= i32::MIN as isize,
                    RelocationSnafu {
                        msg: "address offset overflow in relocation R_X86_64_32S",
                        symbol: symbol.to_owned()
                    }
                );*/
                unsafe {
                    let ptr = code.as_mut_ptr().offset(reloc.offset as isize) as *mut i32;
                    ptr.write_unaligned(val as i32);
                }
                Ok(())
            }
            R_X86_64_PLT32 => {
                let address = match addr {
                    crate::RelocTargetAddr::AotSym(address) => address,
                    crate::RelocTargetAddr::NativeSym(idx) => {
                        code.as_ptr() as usize + code.len() - self.plt_table_size()
                            + idx * PLT_ITEM_SIZE
                    }
                };
                // L + A - P -> i32
                let val = address
                    .overflowing_add_signed(reloc.addend)
                    .0
                    .overflowing_sub(code.as_ptr() as usize + reloc.offset)
                    .0 as isize;
                check!(
                    val <= i32::MAX as isize && val >= i32::MIN as isize,
                    RelocationSnafu {
                        msg: "address offset overflow in relocation R_X86_64_PLT32",
                        symbol: symbol.to_owned()
                    }
                );
                unsafe {
                    let ptr = code.as_mut_ptr().offset(reloc.offset as isize) as *mut i32;
                    ptr.write_unaligned(val as i32);
                }
                Ok(())
            }
            _ => Err(Error::RelocationError {
                msg: "unknown relocation type",
                symbol: symbol.to_owned(),
            }),
        }
    }
    fn get_native_symbol_index(&self, name: &str) -> Option<usize> {
        SYMBOL_MAP.get_index(name)
    }
}
