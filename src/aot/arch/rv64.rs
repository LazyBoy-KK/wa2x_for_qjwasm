use alloc::collections::BTreeMap;

use crate::aot::native::*;
use crate::aot::AOTReloc;
use crate::aot::RelocationSnafu;
use crate::Error;
use super::riscv::*;

#[cfg(target_feature = "c")]
asm_bytes! {
reloc, u8,
{
    "auipc t1, 0",
    "ld t1, 12(t1)",
    "c.jr t1",
    "c.nop",
    ".quad 0x123456789abcdef"
},
}

#[cfg(not(target_feature = "c"))]
asm_bytes! {
reloc, u8,
{
    "auipc t1, 0",
    "ld t1, 12(t1)",
    "jalr x0, 0(t1)",
    ".quad 0x123456789abcdef"
},
}

const PLT_ITEM_SIZE: usize = 20;

#[cfg(test)]
#[test]
fn print_reloc_asm_bytes() {
    let asm = get_reloc_slice();
    assert_eq!(
        0x00000317u32,
        u32::from_le_bytes(asm[0..4].try_into().unwrap())
    );
    assert_eq!(
        0x00c33303u32,
        u32::from_le_bytes(asm[4..8].try_into().unwrap())
    );
    #[cfg(target_feature = "c")]
    {
        assert_eq!(
            0x8302u16,
            u16::from_le_bytes(asm[8..10].try_into().unwrap())
        );
        assert_eq!(
            0x0001u16,
            u16::from_le_bytes(asm[10..12].try_into().unwrap())
        );
    }
    #[cfg(not(target_feature = "c"))]
    {
        assert_eq!(
            0x00030067u32,
            u32::from_le_bytes(asm[8..12].try_into().unwrap())
        );
    }
    assert_eq!(
        0x123456789abcdefu64,
        u64::from_le_bytes(asm[12..20].try_into().unwrap())
    );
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

pub struct Riscv64Reloc {
    plt_asm_bytes: &'static [u8],
    /// map address of PCREL_HI20 auipc instruction to it's lo12 address
    hi20: BTreeMap<usize, u32>,
}

impl Riscv64Reloc {
    pub fn new() -> Self {
        let plt_asm_bytes = get_reloc_slice();
        let hi20 = BTreeMap::new();
        Riscv64Reloc { plt_asm_bytes, hi20 }
    }
}

impl AOTReloc for Riscv64Reloc {
    fn plt_table_size(&self) -> usize {
        PLT_ITEM_SIZE * SYMBOL_MAP.len()
    }
    fn init_plt_table(&self, mut plt: &mut [u8]) -> crate::aot::Result<()> {
        for (_, addr) in SYMBOL_MAP.entries() {
            let (item, remain) = plt.split_at_mut(PLT_ITEM_SIZE);
            plt = remain;
            item[0..12].copy_from_slice(&self.plt_asm_bytes[0..12]);
            let addr_bytes = (*addr as usize).to_le_bytes();
            item[12..20].copy_from_slice(&addr_bytes);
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
        /*println!(
            "do relocation on code {:0x?} {:0x?}, reloc: {:?}, addr: {:0x?}, symbol: {}",
            code.as_ptr(),
            code.len(),
            reloc,
            addr,
            symbol
        );*/
        let address = match addr {
            crate::RelocTargetAddr::AotSym(address) => address,
            crate::RelocTargetAddr::NativeSym(idx) => {
                if reloc.relocation_type == R_RISCV_CALL_PLT {
                    code.as_ptr() as usize + code.len() - self.plt_table_size()
                        + idx * PLT_ITEM_SIZE
                } else {
                    *SYMBOL_MAP.index(idx).unwrap().1 as usize
                }
            }
        };
        check!(
            reloc.offset < code.len(),
            RelocationSnafu {
                msg: "address offset overflow in relocation R_RISCV_CALL_PLT",
                symbol: symbol.to_owned()
            }
        );
        let asm = unsafe { code.as_mut_ptr().offset(reloc.offset as isize) as *mut u32 };

        match reloc.relocation_type {
            R_RISCV_CALL_PLT | R_RISCV_PCREL_HI20 => {
                // S + A - P -> i32
                let val = address
                    .overflowing_add_signed(reloc.addend)
                    .0
                    .overflowing_sub(code.as_ptr() as usize + reloc.offset)
                    .0 as isize;
                check!(
                    val <= i32::MAX as isize && val >= i32::MIN as isize,
                    RelocationSnafu {
                        msg: "address offset overflow in relocation R_RISCV_CALL_PLT",
                        symbol: symbol.to_owned()
                    }
                );
                let (hi, lo) = split_hi_lo((val as i32) as u32);
                match reloc.relocation_type {
                    R_RISCV_CALL_PLT => unsafe {
                        let asm2 = asm.offset(1);
                        let mut asm1_val = asm.read_unaligned();
                        let mut asm2_val = asm2.read_unaligned();
                        if is_auipc(asm1_val) && is_jalr(asm2_val) {
                            asm1_val = set_auipc_imm_hi(asm1_val, hi); // auipc ra, hi
                            asm2_val = set_typei_imm_lo(asm2_val, lo); // jalr ra, lo(ra) => jump to pc + lo + hi
                            asm.write_unaligned(asm1_val);
                            asm2.write_unaligned(asm2_val);
                        } else {
                            todo!("unsupport asm: {:0x?} {:0x?}", asm1_val, asm2_val);
                        }
                    },
                    R_RISCV_PCREL_HI20 => unsafe {
                        let mut asm_val = asm.read_unaligned();
                        if is_auipc(asm_val) {
                            asm_val = set_auipc_imm_hi(asm_val, hi); // auipc a0, hi
                            asm.write_unaligned(asm_val);
                            self.hi20.insert(reloc.offset, lo);
                        } else {
                            println!("unsupport asm: {:0x?}", asm_val);
                        }
                    },
                    _=> unreachable!()
                }
                Ok(())
            }
            R_RISCV_PCREL_LO12_I => {
                if let Some(&lo) = self.hi20.get(&(reloc.addend as usize)) {
                    unsafe {
                        let mut asm_val = asm.read_unaligned();
                        if is_addi(asm_val) {
                            asm_val = set_typei_imm_lo(asm_val, lo); // addi ao, lo(ao)
                            asm.write_unaligned(asm_val);
                        } else {
                            println!("unsupport asm: {:0x?}", asm_val);
                        }
                    }
                } else {
                    return Err(Error::RelocationError {
                        msg: "Missing auipc instruction",
                        symbol: symbol.to_owned(),
                    })
                }
                Ok(())
            }
            R_RISCV_ADD32 => {
                unsafe {
                    let mut asm_val = asm.read_unaligned();
                    asm_val += (address + reloc.addend as usize) as u32;
                    asm.write_unaligned(asm_val)
                }
                Ok(())
            }
            R_RISCV_SUB32 => {
                unsafe {
                    let mut asm_val = asm.read_unaligned();
                    asm_val -= (address + reloc.addend as usize) as u32;
                    asm.write_unaligned(asm_val)
                }
                Ok(())
            }
            _ => {
                println!("unsupported relocation type {} !!!", reloc.relocation_type);
                Err(Error::RelocationError {
                    msg: "unsupported relocation type",
                    symbol: symbol.to_owned(),
                })
            }
        }
    }
    fn get_native_symbol_index(&self, name: &str) -> Option<usize> {
        SYMBOL_MAP.get_index(name)
    }
}
