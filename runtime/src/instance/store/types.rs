// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::{cell::UnsafeCell, mem::size_of};
#[cfg(feature = "std")]
use std::time::Instant;

use super::*;
use crate::{
    instance::{send_sync_ptr::SendSyncPtr, VMRawMemoryInstance},
    ExternType, Func, InstanceInner, MemPtr, Module, TableType,
};

#[derive(Clone, Debug)]
pub enum Extern {
    Func(Func),
    Global(Global),
    Table(Table),
    Memory(Memory),
    SharedMemory(SharedMemory),
}

impl Extern {
    /// Returns the underlying `Func`, if this external is a function.
    ///
    /// Returns `None` if this is not a function.
    pub fn into_func(self) -> Option<Func> {
        match self {
            Extern::Func(func) => Some(func),
            _ => None,
        }
    }

    /// Returns the underlying `Global`, if this external is a global.
    ///
    /// Returns `None` if this is not a global.
    pub fn into_global(self) -> Option<Global> {
        match self {
            Extern::Global(global) => Some(global),
            _ => None,
        }
    }

    /// Returns the underlying `Table`, if this external is a table.
    ///
    /// Returns `None` if this is not a table.
    pub fn into_table(self) -> Option<Table> {
        match self {
            Extern::Table(table) => Some(table),
            _ => None,
        }
    }

    /// Returns the underlying `Memory`, if this external is a memory.
    ///
    /// Returns `None` if this is not a memory.
    pub fn into_memory(self) -> Option<Memory> {
        match self {
            Extern::Memory(memory) => Some(memory),
            _ => None,
        }
    }

    /// Returns the underlying `SharedMemory`, if this external is a shared
    /// memory.
    ///
    /// Returns `None` if this is not a shared memory.
    pub fn into_shared_memory(self) -> Option<SharedMemory> {
        match self {
            Extern::SharedMemory(memory) => Some(memory),
            _ => None,
        }
    }

    /// Returns the type associated with this `Extern`.
    ///
    /// The `store` argument provided must own this `Extern` and is used to look
    /// up type information.
    ///
    /// # Panics
    ///
    /// Panics if this item does not belong to the `store` provided.
    pub fn ty(&self, store: impl AsContext) -> ExternType {
        let store = store.as_context();
        match self {
            Extern::Func(ft) => ExternType::Func(ft.ty(store)),
            Extern::Memory(ft) => ExternType::Memory(ft.ty(store)),
            Extern::SharedMemory(ft) => ExternType::Memory(ft.ty()),
            Extern::Table(tt) => ExternType::Table(tt.ty(store)),
            Extern::Global(gt) => ExternType::Global(gt.ty(store)),
        }
    }
}

impl From<Func> for Extern {
    fn from(value: Func) -> Self {
        Self::Func(value)
    }
}

impl From<Global> for Extern {
    fn from(value: Global) -> Self {
        Self::Global(value)
    }
}

impl From<Table> for Extern {
    fn from(value: Table) -> Self {
        Self::Table(value)
    }
}

impl From<Memory> for Extern {
    fn from(value: Memory) -> Self {
        Self::Memory(value)
    }
}

impl From<SharedMemory> for Extern {
    fn from(value: SharedMemory) -> Self {
        Self::SharedMemory(value)
    }
}

#[derive(Clone, Debug)]
pub struct Export<'instance> {
    /// The name of the export.
    name: &'instance str,

    /// The definition of the export.
    definition: Extern,
}

impl<'instance> Export<'instance> {
    /// Creates a new export which is exported with the given `name` and has the
    /// given `definition`.
    pub(crate) fn new(name: &'instance str, definition: Extern) -> Export<'instance> {
        Export { name, definition }
    }

    /// Returns the name by which this export is known.
    pub fn name(&self) -> &'instance str {
        self.name
    }

    /// Return the `ExternType` of this export.
    ///
    /// # Panics
    ///
    /// Panics if `store` does not own this `Extern`.
    pub fn ty(&self, store: impl AsContext) -> ExternType {
        self.definition.ty(store)
    }

    /// Consume this `Export` and return the contained `Extern`.
    pub fn into_extern(self) -> Extern {
        self.definition
    }

    /// Consume this `Export` and return the contained `Func`, if it's a
    /// function, or `None` otherwise.
    pub fn into_func(self) -> Option<Func> {
        self.definition.into_func()
    }

    /// Consume this `Export` and return the contained `Table`, if it's a table,
    /// or `None` otherwise.
    pub fn into_table(self) -> Option<Table> {
        self.definition.into_table()
    }

    /// Consume this `Export` and return the contained `Memory`, if it's a
    /// memory, or `None` otherwise.
    pub fn into_memory(self) -> Option<Memory> {
        self.definition.into_memory()
    }

    /// Consume this `Export` and return the contained `Global`, if it's a
    /// global, or `None` otherwise.
    pub fn into_global(self) -> Option<Global> {
        self.definition.into_global()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Global(Stored<VMGlobalInstance>);

impl Global {
    pub fn new(mut store: impl AsContextMut, ty: GlobalType, val: Val) -> Result<Global> {
        let inner = VMGlobalInstance::new(ty, val)?;
        let mut store = store.as_context_mut();
        let id = store.insert(inner);
        Ok(Self(id))
    }

    #[inline]
    pub fn ty(&self, store: impl AsContext) -> GlobalType {
        let store = store.as_context();
        store[self.0].ty
    }

    #[inline]
    pub fn get(&self, store: impl AsContextMut) -> Val {
        let store = store.as_context();
        store[self.0].get()
    }

    #[inline]
    pub fn set(&self, mut store: impl AsContextMut, val: Val) -> Result<()> {
        let mut store = store.as_context_mut();
        store[self.0].set(val)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Memory(Stored<VMMemoryInstance>);

impl Memory {
    pub fn new(mut store: impl AsContextMut, ty: MemoryType) -> Result<Memory> {
        let mut store = store.as_context_mut();
        let engine = store.engine();
        let memory = VMMemoryInstance::new(engine, ty)?;
        let id = store.insert(memory);
        Ok(Self(id))
    }

    #[inline]
    pub fn ty(&self, store: impl AsContext) -> MemoryType {
        let store = store.as_context();
        store[self.0].ty()
    }

    #[inline]
    pub fn read(&self, store: impl AsContext, offset: usize, buffer: &mut [u8]) -> Result<()> {
        let store = store.as_context();
        store[self.0].read(offset, buffer)
    }

    #[inline]
    pub fn write(&self, mut store: impl AsContextMut, offset: usize, buffer: &[u8]) -> Result<()> {
        let mut store = store.as_context_mut();
        store[self.0].write(offset, buffer)
    }

    #[inline]
    pub fn data<'a, T: 'a>(&self, store: impl Into<StoreContext<'a, T>>) -> &'a [u8] {
        let store = store.into();
        store[self.0].data()
    }

    #[inline]
    pub fn data_mut<'a, T: 'a>(&self, store: impl Into<StoreContextMut<'a, T>>) -> &'a mut [u8] {
        let mut store = store.into();
        store[self.0].data_mut()
    }

    #[inline]
    pub fn data_and_store_mut<'a, T: 'a>(
        &self,
        store: impl Into<StoreContextMut<'a, T>>,
    ) -> (&'a mut [u8], &'a mut T) {
        let store = store.into();
        let store_data = &mut store.0.data;
        let memory_data = store.0.arena[self.0].data_mut();
        (memory_data, store_data)
    }

    #[inline]
    pub fn data_ptr(&self, store: impl AsContext) -> *mut u8 {
        let store = store.as_context();
        store[self.0].data_ptr()
    }

    #[inline]
    pub fn data_size(&self, store: impl AsContext) -> usize {
        let store = store.as_context();
        store[self.0].data_size()
    }

    #[inline]
    pub fn size(&self, store: impl AsContext) -> u32 {
        let store = store.as_context();
        store[self.0].size()
    }

    pub unsafe fn get<T>(&self, store: impl AsContext, ptr: MemPtr<T>) -> &T {
        let ptr = ptr.guest_addr() as usize;
        let size = self.data_size(store.as_context());
        if ptr + size_of::<T>() >= size {
            panic!(
                "memory out of bound, memory size: 0x{:0x?}, address: 0x{:0x?}",
                size, ptr
            )
        }
        self.data_ptr(store).add(ptr).cast::<T>().as_ref().unwrap()
    }

    pub unsafe fn set<T>(&self, store: impl AsContextMut, ptr: MemPtr<T>, val: T) {
        let ptr = ptr.guest_addr() as usize;
        let size = self.data_size(store.as_context());
        if ptr + size_of::<T>() >= size {
            panic!(
                "memory out of bound, memory size: 0x{:0x?}, address: 0x{:0x?}",
                size, ptr
            )
        }
        self.data_ptr(store).add(ptr).cast::<T>().write(val)
    }

    #[inline]
    pub fn grow(&self, mut store: impl AsContextMut, delta: u32) -> Result<u32> {
        let store = store.as_context_mut();
        let engine = &store.0.engine;
        unsafe { store.0.arena[self.0].grow(&engine, delta) }
    }
}

pub struct SharedMemory {
    raw: VMMemoryInstance,
    engine: Engine,
}

impl Clone for SharedMemory {
    fn clone(&self) -> Self {
        let new_raw = match &self.raw.raw {
            VMRawMemoryInstance::Shared(s) => s.clone(),
            _ => unreachable!(),
        };
        Self {
            raw: VMMemoryInstance {
                raw: VMRawMemoryInstance::Shared(new_raw),
                initial: self.raw.initial,
                maximum: self.raw.maximum,
            },
            engine: self.engine.clone(),
        }
    }
}

impl Debug for SharedMemory {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SharedMemory")
            .field("initial", &self.raw.initial)
            .field("maximum", &self.raw.maximum)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaitResult {
    Ok,
    Mismatch,
    TimedOut,
}

impl SharedMemory {
    pub fn new(engine: &Engine, ty: MemoryType) -> Result<Self> {
        assert!(ty.shared, "MemoryType is not shared memory");
        let raw = VMMemoryInstance::new(engine, ty)?;
        Ok(Self {
            raw,
            engine: engine.clone(),
        })
    }

    #[inline]
    pub fn ty(&self) -> MemoryType {
        self.raw.ty()
    }

    #[inline]
    pub fn size(&self) -> u32 {
        self.raw.size()
    }

    #[inline]
    pub fn data_size(&self) -> usize {
        self.raw.data_size()
    }

    #[inline]
    pub fn data(&self) -> &[UnsafeCell<u8>] {
        unsafe { core::slice::from_raw_parts(self.raw.data_ptr().cast(), self.data_size()) }
    }

    #[inline]
    pub fn grow(&self, delta: u32) -> Result<u32> {
        unsafe { self.raw.grow(&self.engine, delta) }
    }

    pub fn atomic_notify(&self, addr: u32, count: u32) -> Result<u32> {
        todo!()
    }

    #[cfg(feature = "std")]
    pub fn atomic_wait32(
        &self,
        addr: u32,
        expected: u32,
        timeout: Option<Instant>,
    ) -> Result<WaitResult> {
        todo!()
    }

    #[cfg(feature = "std")]
    pub fn atomic_wait64(
        &self,
        addr: u32,
        expected: u64,
        timeout: Option<Instant>,
    ) -> Result<WaitResult> {
        todo!()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Table(Stored<VMTableInstance>);

impl Table {
    pub fn new(mut store: impl AsContextMut, ty: TableType, init: Val) -> Result<Self> {
        let mut store = store.as_context_mut();
        let engine = store.engine();
        let table = VMTableInstance::new(engine, ty, init)?;
        let id = store.insert(table);
        Ok(Self(id))
    }

    #[inline]
    pub fn ty(&self, store: impl AsContext) -> TableType {
        let store = store.as_context();
        store[self.0].ty()
    }

    #[inline]
    pub fn get(&self, mut store: impl AsContextMut, index: u32) -> Option<Val> {
        let store = store.as_context_mut();
        store[self.0].get(index)
    }

    #[inline]
    pub fn set(&self, mut store: impl AsContextMut, index: u32, val: Val) -> Result<()> {
        let mut store = store.as_context_mut();
        store[self.0].set(index, val)
    }

    #[inline]
    pub fn size(&self, store: impl AsContext) -> u32 {
        let store = store.as_context();
        store[self.0].size()
    }

    #[inline]
    pub fn grow(&self, mut store: impl AsContextMut, delta: u32, init: Val) -> Result<u32> {
        let mut store = store.as_context_mut();
        store[self.0].grow(delta, init)
    }

    #[inline]
    pub fn copy(
        mut store: impl AsContextMut,
        dst_table: &Table,
        dst_index: u32,
        src_table: &Table,
        src_index: u32,
        len: u32,
    ) -> Result<()> {
        let mut store = store.as_context_mut();
        // let dst = &mut store[dst_table.0];
        // let src = &store[src_table.0];
        // VMTableInstance::copy(dst, dst_index, src, src_index, len)
        todo!()
    }

    #[inline]
    pub fn fill(&self, mut store: impl AsContextMut, dst: u32, val: Val, len: u32) -> Result<()> {
        let mut store = store.as_context_mut();
        store[self.0].fill(dst, val, len)
    }
}

#[derive(Clone, Debug)]
pub struct Instance(Stored<InstanceHandle>);

impl Instance {
    pub fn new(
        mut store: impl AsContextMut,
        module: &Module,
        imports: &[Extern],
    ) -> Result<Instance> {
        assert!(imports.is_empty(), "import is WIP");
        let mut store = store.as_context_mut();
        let mut raw_instance = InstanceInner::new(module.to_owned())?;
        let handle = InstanceHandle {
            instance: SendSyncPtr::new(raw_instance),
        };
        let instance = Instance(store.insert(handle));
        let host = HostState {
            store: store.as_context_mut().as_raw(),
            id: instance.clone(),
        };
        unsafe { raw_instance.as_mut().set_host_state(Box::new(host)) };
        Ok(instance)
    }

    pub fn as_inner(&self, mut store: impl AsContextMut) -> &mut InstanceInner {
        let mut store = store.as_context_mut();
        unsafe { store[self.0].instance.as_mut() }
    }

    // pub fn exports<'a, T: 'a>(&'a self, store: impl Into<StoreContextMut<'a, T>>)
    // -> impl ExactSizeIterator<Item = Export<'a>> + 'a { todo!()
    // }

    pub fn get_export(&self, store: impl AsContextMut, name: &str) -> Option<Extern> {
        todo!()
    }

    pub fn get_func(&self, store: impl AsContextMut, name: &str) -> Option<Func> {
        self.get_export(store, name).and_then(|e| e.into_func())
    }

    // pub fn get_typed_func<Params, Results>(
    //     &self,
    //     store: impl AsContextMut,
    //     name: &str
    // ) -> Result<TypedFunc<Params, Results>> {

    // }

    pub fn get_table(&self, store: impl AsContextMut, name: &str) -> Option<Table> {
        self.get_export(store, name)?.into_table()
    }

    pub fn get_memory(&self, store: impl AsContextMut, name: &str) -> Option<Memory> {
        self.get_export(store, name)?.into_memory()
    }

    pub fn get_shared_memory(&self, store: impl AsContextMut, name: &str) -> Option<SharedMemory> {
        self.get_export(store, name)?.into_shared_memory()
    }

    pub fn get_global(&self, store: impl AsContextMut, name: &str) -> Option<Global> {
        self.get_export(store, name)?.into_global()
    }
}
