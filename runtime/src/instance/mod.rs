// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

mod inner;
mod send_sync_ptr;
mod simple;
mod store;

pub use inner::InstanceInner;
pub use inner::{
    MemPtr, VMContext, VMFuncRef, VMGlobalInstance, VMMemoryInstance, VMRawMemoryInstance,
    VMTableInstance,
};
pub use store::{
    AsContext, AsContextMut, Caller, Export, Extern, Func, Global, Instance, InstanceHandle,
    Linker, Memory, SharedMemory, Store, StoreContext, StoreContextMut, Table, WaitResult,
};
