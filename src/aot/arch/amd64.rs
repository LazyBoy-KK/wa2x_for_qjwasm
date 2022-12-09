use crate::aot::AOTReloc;

asm_bytes! {
reloc, u8,
{
    "mov rax, 0x123456789abcdef",
    "jmp rax"
},
}

#[test]
fn print_reloc_asm_bytes() {
    println!("{:02x?}", get_reloc_slice())
}

asm_bytes! {
    funcs,
    usize,
{
    ".quad {}",
    ".quad {}",
    ".quad {}"
},
    sym aot_register,
    sym aot_deregister,
    sym foo
}

#[test]
fn print_funcs_asm_bytes() {
    println!("{:02x?}", get_funcs_slice());
    println!("{:08x?}", aot_register as usize);
    println!("{:08x?}", aot_deregister as usize);
    println!("{:08x?}", foo as usize);
    aot_deregister(1);
}

pub struct Amd64Reloc {
    /// size of plt asm
    plt_item_size: usize,
    plt_asm_bytes: &'static [u8],
}

impl Amd64Reloc {
    pub fn new() -> Self {
        let plt_asm_bytes = get_reloc_slice();
        Amd64Reloc {
            plt_item_size: plt_asm_bytes.len(),
            plt_asm_bytes,
        }
    }
}

#[no_mangle]
extern "C" fn aot_register() {}
#[no_mangle]
extern "C" fn aot_deregister(idx: usize) {
    println!("{idx}");
}

#[no_mangle]
extern "C" fn foo() {}

fn get() {
    let funcs = &[aot_deregister as usize];
}

static SYMBOL_MAP: phf::OrderedMap<&'static str, usize> = unsafe {
    phf::phf_ordered_map! {
       /* "aot_register" => std::mem::transmute({
            let aot_register = aot_register;
            aot_register
        }),
        "aot_deregister" => std::mem::transmute({
            let aot_register = aot_register;
            aot_register
        }),*/
    }
};

impl AOTReloc for Amd64Reloc {
    fn plt_table_size(&self) -> usize {
        self.plt_item_size * SYMBOL_MAP.len()
    }
    fn init_plt_table(&self, plt: &mut [u8]) -> crate::aot::Result<()> {
        for i in 0..SYMBOL_MAP.len() {}
        todo!()
    }
    fn apply_relocation(
        &self,
        code: &mut [u8],
        reloc: &crate::aot::AOTRelocation,
        addr: crate::aot::RelocTargetAddr,
    ) -> crate::aot::Result<()> {
        println!(
            "do relocation on code {:x?}, reloc {:x?}, addr {:x?}",
            code.as_ptr(),
            reloc,
            addr
        );
        todo!()
    }
    fn native_symbol_table(&self) -> &'static phf::OrderedMap<&'static str, usize> {
        &SYMBOL_MAP
    }
}
