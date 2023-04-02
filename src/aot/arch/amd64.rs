use alloc::borrow::ToOwned;
use core::mem::size_of;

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
    assert_eq!(
        [0x48, 0xb8, 0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01, 0xff, 0xe0],
        get_reloc_slice()
    );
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
}

impl Amd64Reloc {
    pub fn new() -> Self {
        let plt_asm_bytes = get_reloc_slice();
        Amd64Reloc { plt_asm_bytes }
    }
}

impl AOTReloc for Amd64Reloc {
    fn plt_table_size(&self) -> usize {
        PLT_ITEM_SIZE * SYMBOL_MAP.len()
    }
    fn init_plt_table(&self, mut plt: &mut [u8]) -> crate::aot::Result<()> {
        for (_, addr) in SYMBOL_MAP.entries() {
            let (item, remain) = plt.split_at_mut(PLT_ITEM_SIZE);
            plt = remain;
            let addr_bytes = (*addr as usize).to_le_bytes();
            item[0] = self.plt_asm_bytes[0];
            item[1] = self.plt_asm_bytes[1];
            item[2..10].copy_from_slice(&addr_bytes);
            item[10] = self.plt_asm_bytes[10];
            item[11] = self.plt_asm_bytes[11];
        }
        Ok(())
    }
    fn apply_relocation(
        &mut self,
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
        match reloc.relocation_type {
            R_X86_64_PC32 | R_X86_64_PLT32 => {
                let address = match addr {
                    crate::RelocTargetAddr::AotSym(address) => address,
                    crate::RelocTargetAddr::NativeSym(idx) => {
                        if reloc.relocation_type == R_X86_64_PLT32 {
                            code.as_ptr() as usize + code.len() - self.plt_table_size()
                                + idx * PLT_ITEM_SIZE
                        } else {
                            *SYMBOL_MAP.index(idx).unwrap().1 as usize
                        }
                    }
                };
                // S + A - P -> i32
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
            R_X86_64_64 => Err(Error::RelocationError {
                msg: "unsupported relocation type R_X86_64_64",
                symbol: symbol.to_owned(),
            }),
            R_X86_64_32 => Err(Error::RelocationError {
                msg: "unsupported relocation type R_X86_64_32",
                symbol: symbol.to_owned(),
            }),
            R_X86_64_32S => Err(Error::RelocationError {
                msg: "unsupported relocation type R_X86_64_32S",
                symbol: symbol.to_owned(),
            }),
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
