// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

mod inner;
mod linker;
mod send_sync_ptr;
mod simple;
mod store;

pub(crate) use inner::{
    InstanceHandle, MemPtr, VMContext, VMFuncRef, VMGlobalInstance,
    VMMemoryInstance, VMRawMemoryInstance, VMTableInstance,
};
pub use inner::InstanceInner;
pub use linker::Linker;
pub use store::{
    AsContext, AsContextMut, Caller, Export, Extern, Func, Global, Instance, Memory, SharedMemory,
    Store, StoreContext, StoreContextMut, Table, WaitResult,
};
