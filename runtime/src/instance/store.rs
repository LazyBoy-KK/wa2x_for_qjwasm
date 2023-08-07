
pub struct Instance {
}

impl Instance {
    pub fn exports(&self) -> () {}

    pub fn get_export(&self, name: &str) -> () {}

    pub fn get_func(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_typed_func(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_memory(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_global(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_table(&self, name: &str) -> Option<()> {
        None
    }
}
