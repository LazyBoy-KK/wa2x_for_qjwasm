use crate::module::Module;

impl Module {
    // accept aot file only
    #[cfg(feature = "elf_loader")]
    pub unsafe fn from_aot(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        todo!() // FIXME:
    }
}
