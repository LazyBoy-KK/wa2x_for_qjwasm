use crate::module::Module;

impl Module {
    // accept wasm
    #[cfg(feature = "jit")]
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        for payload in Parser::new(0).parse_all(binary) {
            todo!() // feed to parse_core_wasm_bytes and Metadata::parse_section // FIXME:
        }
    }
}