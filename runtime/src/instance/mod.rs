mod inner;
mod linker;
mod send_sync_ptr;
mod simple;
mod store;

pub(crate) use inner::{VMContext, VMMemoryInstance, MemPtr};
pub use inner::InstanceInner;