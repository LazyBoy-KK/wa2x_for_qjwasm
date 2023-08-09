use crate::module::Module;
use std::path::Path;

impl Module {
    // accept wasm
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        for payload in Parser::new(0).parse_all(binary) {
            todo!() // feed to parse_core_wasm_bytes and Metadata::parse_section // FIXME:
        }
    }

    // available with jit
    pub fn serialize(&self, path: AsRef<Path>) -> Result<()> {
        todo!()
    }
}
