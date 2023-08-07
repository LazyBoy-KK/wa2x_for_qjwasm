use crate::module::Module;

impl Module {
    // available with jit
    #[cfg(feature = "jit")]
    pub fn serialize(&self) -> Result<Vec<u8>> {
        todo!()
    }
}