mod inner;
mod linker;
mod send_sync_ptr;
mod simple;
mod store;

pub use inner::InstanceInner;
pub(crate) use inner::{MemPtr, VMContext, VMGlobalInstance, VMMemoryInstance, VMTableInstance};
