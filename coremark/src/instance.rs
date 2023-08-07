use std::sync::Arc;

use wasmparser::GlobalType;

use crate::module::Module;

pub struct Instance {
    pub(crate) inner: Arc<InstanceInner>,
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

#[repr(C, align(16))]
pub(crate) struct InstanceInner {
    module: Module,
    store: Box<crate::WasiState>,
    maker: core::marker::PhantomPinned,
}

pub struct Global {
    ty: GlobalType,
}

pub(crate) enum GlobalInner {
    
}

#[derive(Clone, Copy)]
pub(crate) union RawVal {
    i32: i32,
    i64: i64,
    f32: f32,
    f64: f64,
}
