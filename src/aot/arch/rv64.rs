use alloc::vec::Vec;
use core::mem::size_of;

use crate::aot::native::*;
use crate::aot::AOTReloc;
use crate::aot::RelocationSnafu;
use crate::Error;

asm_bytes! {
reloc, u8,
{
    "nop"
},
}

const PLT_ITEM_SIZE: usize = 12;

#[cfg(test)]
#[test]
fn print_reloc_asm_bytes() {
    assert_eq!(get_reloc_slice().len(), PLT_ITEM_SIZE);
}

macros::register_function! {
    SYMBOL_MAP = [
        aot_set_exception_with_id,
        aot_invoke_native,
        aot_call_indirect,
        aot_enlarge_memory,
        aot_set_exception,
        aot_check_app_addr_and_convert
    ]
}

pub struct Riscv64Reloc {
    plt_asm_bytes: &'static [u8],
    symbol_maps: Vec<usize>,
}

impl Riscv64Reloc {
    pub fn new() -> Self {
        let plt_asm_bytes = get_reloc_slice();
        Riscv64Reloc {
            plt_asm_bytes,
            symbol_maps: get_symbol_map(),
        }
    }
}

impl AOTReloc for Riscv64Reloc {
    fn plt_table_size(&self) -> usize {
        PLT_ITEM_SIZE * SYMBOL_MAP.len()
    }
    fn init_plt_table(&self, mut plt: &mut [u8]) -> crate::aot::Result<()> {
        Ok(())
    }
    fn apply_relocation(
        &self,
        code: &mut [u8],
        reloc: &crate::aot::AOTRelocation,
        addr: crate::aot::RelocTargetAddr,
        symbol: &str,
    ) -> crate::aot::Result<()> {
        /*println!(
            "do relocation on code {:0x?} {:0x?}, reloc: {:0x?}, addr: {:0x?}, symbol: {}",
            code.as_ptr(),
            code.len(),
            reloc,
            addr,
            symbol
        );*/
        Ok(())
    }
    fn get_native_symbol_index(&self, name: &str) -> Option<usize> {
        SYMBOL_MAP.get_index(name)
    }
}
