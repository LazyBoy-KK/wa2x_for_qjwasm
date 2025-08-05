// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

mod inner;
mod send_sync_ptr;
mod simple;
mod store;

pub use inner::{
    InstanceInner, MemPtr, Ref, VMArrayCall, VMArrayCallContext, VMContext, VMFuncRef,
    VMGlobalInstance, VMMemoryInstance, VMRawMemoryInstance, VMRawTableInstance,
    VMSharedMemoryInstance, VMStoredMemoryInstance, VMTableInstance, WaitResult,
};
pub use send_sync_ptr::SendSyncPtr;
pub use store::{
    AsContext, AsContextMut, Caller, Export, Extern, ExternRef, Func, Global, Instance,
    InstanceHandle, Linker, Memory, SharedMemory, Store, StoreContext, StoreContextMut, Table,
    VMExternRef,
};
#[cfg(feature = "quickjs-wasm")]
pub use store::CustomExternRef;
