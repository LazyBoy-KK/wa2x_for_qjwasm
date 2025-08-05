// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{borrow::ToOwned, vec, vec::Vec};
use core::{
    any::Any, cell::UnsafeCell, mem::size_of, ptr::NonNull, sync::atomic::AtomicU64, time::Duration,
};

use wasmparser::ExternalKind;

use super::*;
use crate::{module::*, *};

#[derive(Clone, Debug)]
pub enum Extern {
    Func(Func),
    Global(Global),
    Table(Table),
    Memory(Memory),
    #[cfg(feature = "threads")]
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
    #[cfg(feature = "threads")]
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

#[cfg(feature = "threads")]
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
        let global = VMGlobalInstance::new(ty, val)?;
        let store = store.as_context_mut();
        let id = Self::from_raw(&mut store.0.arena, global);
        store
            .0
            .arena
            .externs
            .push(ExternDefinedItem::Global(id.0.index));
        Ok(id)
    }

    #[inline]
    fn from_raw(store: &mut StoreArena, global: VMGlobalInstance) -> Global {
        Self(store.insert(global))
    }

    #[inline]
    pub fn ty(&self, store: impl AsContext) -> GlobalType {
        let store = store.as_context();
        store[self.0].ty()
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
        let store = store.as_context_mut();
        let engine = store.engine();
        let memory = VMMemoryInstance::new(engine, ty)?;
        let id = Self::from_raw(&mut store.0.arena, memory);
        store
            .0
            .arena
            .externs
            .push(ExternDefinedItem::Memory(id.0.index));
        Ok(id)
    }

    #[inline]
    fn from_raw(store: &mut StoreArena, memory: VMMemoryInstance) -> Memory {
        Self(store.insert(memory))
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
        unsafe { store.0.arena[self.0].grow(engine, delta) }
    }
}

#[cfg(feature = "threads")]
pub struct SharedMemory {
    inner: Box<SharedMemoryInner>,
}

#[cfg(feature = "threads")]
struct SharedMemoryInner {
    raw: VMMemoryInstance,
    engine: Engine,
}

#[cfg(feature = "threads")]
impl Clone for SharedMemory {
    fn clone(&self) -> Self {
        let new_raw = match &self.inner.raw.raw {
            VMRawMemoryInstance::Shared(s) => s.clone(),
            _ => unreachable!(),
        };
        Self {
            inner: Box::new(SharedMemoryInner {
                raw: VMMemoryInstance {
                    raw: VMRawMemoryInstance::Shared(new_raw),
                    initial: self.inner.raw.initial,
                },
                engine: self.inner.engine.clone(),
            }),
        }
    }
}

#[cfg(feature = "threads")]
impl Debug for SharedMemory {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SharedMemory")
            .field("initial", &self.inner.raw.initial)
            .field("maximum", &self.inner.raw.maximum())
            .finish()
    }
}

#[cfg(feature = "threads")]
impl SharedMemory {
    pub fn new(engine: &Engine, ty: MemoryType) -> Result<Self> {
        assert!(ty.shared, "MemoryType is not shared memory");
        let raw = VMMemoryInstance::new(engine, ty)?;
        Ok(Self {
            inner: Box::new(SharedMemoryInner {
                raw,
                engine: engine.clone(),
            }),
        })
    }

    #[inline]
    pub fn ty(&self) -> MemoryType {
        self.inner.raw.ty()
    }

    #[inline]
    pub fn size(&self) -> u32 {
        self.inner.raw.size()
    }

    #[inline]
    pub fn data_size(&self) -> usize {
        self.inner.raw.data_size()
    }

    #[inline]
    pub fn data(&self) -> &[UnsafeCell<u8>] {
        unsafe { core::slice::from_raw_parts(self.inner.raw.data_ptr().cast(), self.data_size()) }
    }

    #[inline]
    pub fn grow(&self, delta: u32) -> Result<u32> {
        unsafe { self.inner.raw.grow(&self.inner.engine, delta) }
    }

    pub fn as_raw(&self) -> &VMSharedMemoryInstance {
        match self.inner.raw.raw {
            VMRawMemoryInstance::Shared(ref s) => s,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }

    pub fn atomic_notify(&self, addr: u32, count: u32) -> Result<u32> {
        if addr as usize >= self.data_size() {
            return Err(Box::new(Error::MemoryOverflow));
        }
        if addr % 4 != 0 {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::HeapMisaligned,
            }));
        }
        let addr = unsafe {
            self.inner
                .raw
                .data_ptr()
                .add(addr as usize)
                .cast_const()
                .cast::<AtomicU32>()
                .as_ref()
                .unwrap()
        };
        let res = self.as_raw().inner.atomic_notify(addr, count);
        Ok(res)
    }

    pub fn atomic_wait32(
        &self,
        addr: u32,
        expected: u32,
        timeout: Option<Duration>,
    ) -> Result<WaitResult> {
        if addr as usize >= self.data_size() {
            return Err(Box::new(Error::MemoryOverflow));
        }
        if addr % 4 != 0 {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::HeapMisaligned,
            }));
        }
        let addr = unsafe {
            self.inner
                .raw
                .data_ptr()
                .add(addr as usize)
                .cast_const()
                .cast::<AtomicU32>()
                .as_ref()
                .unwrap()
        };
        let res = self.as_raw().inner.atomic_wait32(addr, expected, timeout);
        Ok(res)
    }

    pub fn atomic_wait64(
        &self,
        addr: u32,
        expected: u64,
        timeout: Option<Duration>,
    ) -> Result<WaitResult> {
        if addr as usize >= self.data_size() {
            return Err(Box::new(Error::MemoryOverflow));
        }
        if addr % 4 != 0 {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::HeapMisaligned,
            }));
        }
        let addr = unsafe {
            self.inner
                .raw
                .data_ptr()
                .add(addr as usize)
                .cast_const()
                .cast::<AtomicU64>()
                .as_ref()
                .unwrap()
        };
        let res = self.as_raw().inner.atomic_wait64(addr, expected, timeout);
        Ok(res)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Table(Stored<VMTableInstance>);

impl Table {
    pub fn new(mut store: impl AsContextMut, ty: TableType, init: Val) -> Result<Self> {
        let store = store.as_context_mut();
        let table = match ty.element_type {
            RefType::FUNCREF => {
                let init = init
                    .funcref()
                    .ok_or_else(|| Box::new(Error::TypeMismatch))?;
                let func = unsafe { Ref::to_func(init) };
                let engine = store.engine();
                VMTableInstance::new_func(engine, ty, func)?
            }
            RefType::EXTERNREF => {
                let init = init
                    .externref()
                    .ok_or_else(|| Box::new(Error::TypeMismatch))?;
                let engine = store.engine();
                VMTableInstance::new_extern(engine, ty, init.into())?
            }
            _ => return Err(Box::new(Error::TypeMismatch)),
        };
        let id = Self::from_raw(&mut store.0.arena, table);
        store
            .0
            .arena
            .externs
            .push(ExternDefinedItem::Table(id.0.index));
        Ok(id)
    }

    #[inline]
    fn from_raw(store: &mut StoreArena, table: VMTableInstance) -> Table {
        Self(store.insert(table))
    }

    #[inline]
    pub fn ty(&self, store: impl AsContext) -> TableType {
        let store = store.as_context();
        store[self.0].ty()
    }

    #[inline]
    pub fn get(&self, mut store: impl AsContextMut, index: u32) -> Option<Val> {
        let store = store.as_context_mut();
        match store[self.0].get(index)? {
            Ref::FuncRef(func) => Some(Val::FuncRef(func)),
            Ref::ExternRef(externref) => Some(Val::ExternRef(externref.into())),
        }
    }

    #[inline]
    pub fn set(&self, mut store: impl AsContextMut, index: u32, val: Val) -> Result<()> {
        let mut store = store.as_context_mut();
        match self.ty(&store).element_type {
            RefType::FUNCREF => {
                let val = val.funcref().ok_or_else(|| Box::new(Error::TypeMismatch))?;
                let func = unsafe { Ref::to_func(val) };
                let table = &mut store[self.0];
                if index >= table.size() {
                    return Err(Box::new(Error::Trap {
                        reason: TrapEnum::TableOutOfBounds,
                    }));
                }
                unsafe { table.set_func(index, func) }
            }
            RefType::EXTERNREF => {
                let val = val
                    .externref()
                    .ok_or_else(|| Box::new(Error::TypeMismatch))?;
                let table = &mut store[self.0];
                if index >= table.size() {
                    return Err(Box::new(Error::Trap {
                        reason: TrapEnum::TableOutOfBounds,
                    }));
                }
                unsafe { table.set_externref(index, val.into()) }
            }
            _ => todo!(
                "unsupported element type: {:?}",
                self.ty(store).element_type
            ),
        };
        Ok(())
    }

    #[inline]
    pub fn size(&self, store: impl AsContext) -> u32 {
        let store = store.as_context();
        store[self.0].size()
    }

    #[inline]
    pub fn grow(&self, mut store: impl AsContextMut, delta: u32, init: Val) -> Result<u32> {
        let mut store = store.as_context_mut();
        let init = init
            .into_ref()
            .ok_or_else(|| Box::new(Error::TypeMismatch))?;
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
        let arena = &mut store.as_context_mut().0.arena;
        dst_table.0.assert_belong_to(arena);
        src_table.0.assert_belong_to(arena);
        let tables = VMTableInstance::list_mut(arena);
        if dst_table.0 == src_table.0 {
            Err(Box::new(Error::InvalidValue))
        } else {
            let [dst, src] = unsafe {
                tables.get_disjoint_unchecked_mut([dst_table.0.index(), src_table.0.index()])
            };
            VMTableInstance::copy(dst, dst_index, src, src_index, len)
        }
    }

    #[inline]
    pub fn fill(&self, mut store: impl AsContextMut, dst: u32, val: Val, len: u32) -> Result<()> {
        let mut store = store.as_context_mut();
        match self.ty(&store).element_type {
            RefType::FUNCREF => {
                let val = val.funcref().ok_or_else(|| Box::new(Error::TypeMismatch))?;
                let func = unsafe { Ref::to_func(val) };
                let table = &mut store[self.0];
                if (table.size() as usize) < dst as usize + len as usize {
                    return Err(Box::new(Error::Trap {
                        reason: TrapEnum::TableOutOfBounds,
                    }));
                }
                unsafe { table.fill_func(dst, func, len) }
            }
            RefType::EXTERNREF => {
                let val = val
                    .externref()
                    .ok_or_else(|| Box::new(Error::TypeMismatch))?;
                let table = &mut store[self.0];
                if (table.size() as usize) < dst as usize + len as usize {
                    return Err(Box::new(Error::Trap {
                        reason: TrapEnum::TableOutOfBounds,
                    }));
                }
                unsafe { table.fill_externref(dst, val.into(), len) }
            }
            _ => todo!(
                "unsupported element type: {:?}",
                self.ty(store).element_type
            ),
        };
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Instance(Stored<InstanceHandle>);

impl Instance {
    pub fn new(
        mut store: impl AsContextMut,
        module: &Module,
        imports: &[Extern],
    ) -> Result<Instance> {
        let mut store = store.as_context_mut();
        let instance = Self::new_inner(&mut store.0.arena, module, imports)?;
        let host = HostState {
            store: store.as_context_mut().into_raw(),
            id: instance,
        };
        store[instance.0].as_mut().set_host_state(Box::new(host));
        unsafe { store[instance.0].as_mut().start()? };
        Ok(instance)
    }

    fn new_inner(store: &mut StoreArena, module: &Module, imports: &[Extern]) -> Result<Instance> {
        let mut raw_instance = InstanceInner::new(module.to_owned());
        match unsafe { Self::init(store, imports, raw_instance, true) } {
            Ok(handle) => Ok(Instance(store.insert(handle))),
            Err((inst, e)) => {
                if let Some(inst) = inst {
                    store.insert(inst);
                } else {
                    unsafe {
                        raw_instance.as_mut().drop_manually();
                        InstanceInner::dealloc(raw_instance.as_ptr())
                    }
                }
                Err(e)
            }
        }
    }

    unsafe fn init(
        store: &mut StoreArena,
        imports: &[Extern],
        mut instance: NonNull<InstanceInner>,
        type_check: bool,
    ) -> core::result::Result<InstanceHandle, (Option<InstanceHandle>, Box<Error>)> {
        let module = instance.as_ref().module();
        let inst = instance.as_mut();
        let (imports, import_table) =
            Self::init_imports(store, imports, inst, type_check).map_err(|e| (None, e))?;
        let res = inst.init_vmctx();
        let exports_len = module.metadata().exports.len();
        let inst = InstanceHandle {
            instance: SendSyncPtr::new(instance),
            imports,
            exports: vec![None; exports_len],
        };
        match res {
            Err(res) => {
                // https://github.com/WebAssembly/bulk-memory-operations/pull/62
                // Initialized segments persist after instantiation failure
                // if the module has an import memory, and the import memory has been initialized by
                // data segments of this module, and the module failed to instantiate, the data should
                // be still in the memory.
                // But if the module has an import table, and the import table has been initialized by
                // elem segments of this module, and the module failed to instantiate, the table contains
                // function from this instance, and tis instance should not be dropped.
                if import_table {
                    return Err((Some(inst), res));
                } else {
                    return Err((None, res));
                }
            }
            Ok(_) => Ok(inst),
        }
    }

    /// result: (imports, have import table)
    #[inline]
    unsafe fn init_imports(
        store: &mut StoreArena,
        imports: &[Extern],
        inst: &mut InstanceInner,
        type_check: bool,
    ) -> Result<(Vec<Extern>, bool)> {
        let module = inst.module();
        if module.metadata().imports.len() != imports.len() {
            return Error::unresolved_import();
        }
        let mut imports = imports.to_owned();
        let mut import_table = false;
        for (import, item) in imports.iter_mut().zip(&module.metadata().imports) {
            match item.ty {
                ExternalKind::Global => {
                    let global = import
                        .clone()
                        .into_global()
                        .ok_or_else(|| Box::new(Error::IncompatibleImport))?;
                    let ty = &module.offsets().globals[item.index as usize];
                    let global = &store[global.0];
                    if type_check {
                        global.type_check(ty)?;
                    }
                    let ty = match ty {
                        VMGlobal::Mut(g) => g,
                        VMGlobal::Const(_) => unreachable!(),
                    };
                    inst.init_import_global(ty, global);
                }
                ExternalKind::Memory => {
                    let memory = import
                        .clone()
                        .into_memory()
                        .ok_or_else(|| Box::new(Error::IncompatibleImport))?;
                    let ty = module.offsets().memory.as_ref().unwrap(); // unwrap because item.ty is Memory
                    let mem = &store[memory.0];
                    if type_check {
                        mem.type_check(ty)?;
                    }
                    inst.init_import_memory(ty, &mem.raw);
                }
                ExternalKind::Func => {
                    let func = import
                        .clone()
                        .into_func()
                        .ok_or_else(|| Box::new(Error::IncompatibleImport))?;
                    let import_ty = &module.offsets().import_funcs[item.index as usize];
                    let func = &store[func.0];
                    let func = match func {
                        StoredFuncRef::Wasm(func) => {
                            let mut func = *func;
                            let ty = func.ty();
                            if type_check {
                                module.type_check(ty, import_ty.type_index)?;
                                if import_ty.linkage != ImportFuncLinkage::FuncRef {
                                    return Err(Box::new(Error::IncompatibleImport));
                                }
                            }
                            func.type_index = import_ty.type_index;
                            func.caller = inst.vmctx();
                            func
                        }
                        StoredFuncRef::HostNativeCall { native_call, ty } => {
                            if type_check {
                                module.type_check(ty, import_ty.type_index)?;
                            }
                            VMFuncRef {
                                native_call: native_call.as_ptr(),
                                vmctx: inst.vmctx(),
                                type_index: import_ty.type_index,
                                offset: import_ty.offset,
                                caller: inst.vmctx(),
                            }
                        }
                        StoredFuncRef::HostArrayCall {
                            array_call,
                            trampoline,
                            ty,
                        } => {
                            if type_check {
                                module.type_check(ty, import_ty.type_index)?;
                                if import_ty.linkage != ImportFuncLinkage::FuncRef {
                                    return Err(Box::new(Error::IncompatibleImport));
                                }
                            }
                            let ctx = VMArrayCallContext {
                                trampoline: NonNull::new(*trampoline as *mut _).unwrap(),
                                vmctx: inst.vmctx(),
                            };
                            let array_call = array_call.as_ref();
                            type ArrayCall = dyn Fn(*mut VMContext, *mut ValRaw) -> Result<()>;
                            let array_call = core::mem::transmute::<
                                &ArrayCall,
                                &(dyn Any + Send + Sync),
                            >(array_call);
                            let call = VMArrayCall::new(array_call, ctx);
                            let vmctx = call.into_vmctx();
                            let trampoline = module.metadata().trampoline.w2a
                                [import_ty.type_index as usize]
                                .unwrap();
                            let funcref = VMFuncRef {
                                native_call: trampoline.as_ptr(),
                                vmctx,
                                type_index: import_ty.type_index,
                                offset: import_ty.offset,
                                caller: inst.vmctx(),
                            };
                            let new_func = Func::from_raw(store, StoredFuncRef::Wasm(funcref));
                            store
                                .externs
                                .push(ExternDefinedItem::Func(new_func.0.index));
                            *import = Extern::Func(new_func);
                            funcref
                        }
                    };
                    inst.init_import_func(import_ty, func);
                }
                ExternalKind::Table => {
                    let table = import
                        .clone()
                        .into_table()
                        .ok_or_else(|| Box::new(Error::IncompatibleImport))?;
                    let ty = &module.offsets().tables[item.index as usize];
                    let table = &store[table.0];
                    if type_check {
                        table.type_check(ty)?;
                    }
                    match &table.raw {
                        VMRawTableInstance::FuncRefIndirect(t) => inst.init_import_table(ty, t),
                        VMRawTableInstance::ExternRefIndirect(t) => inst.init_import_table(ty, t),
                        _ => unreachable!(),
                    };
                    import_table = true;
                }
                ExternalKind::Tag => todo!("wasm exception"),
            }
        }
        Ok((imports, import_table))
    }

    pub fn exports<'a, T: 'a>(
        &'a self,
        store: impl Into<StoreContextMut<'a, T>>,
    ) -> impl ExactSizeIterator<Item = Export<'a>> + 'a {
        self._exports(&mut store.into().0.arena)
    }

    fn _exports<'a>(
        &'a self,
        store: &'a mut StoreArena,
    ) -> impl ExactSizeIterator<Item = Export<'a>> + 'a {
        let instance: &mut InstanceHandle = &mut store[self.0];
        let module = unsafe { instance.instance.as_mut() }.module();
        let mut exports = core::mem::take(&mut instance.exports);
        for (ext, item) in exports.iter_mut().zip(&module.metadata().exports) {
            if ext.is_none() {
                *ext = Some(self._get_export(store, item))
            }
        }
        let instance: &mut InstanceHandle = &mut store[self.0];
        instance.exports = exports;
        let inner = unsafe { instance.instance.as_ref() };
        inner
            .module
            .metadata()
            .exports
            .iter()
            .zip(&instance.exports)
            .map(|(item, ext)| Export::new(item.name, ext.clone().unwrap()))
    }

    pub fn get_export(&self, mut store: impl AsContextMut, name: &str) -> Option<Extern> {
        let mut store = store.as_context_mut();
        let instance = &mut store[self.0];
        let inner = unsafe { instance.instance.as_mut() };
        let index = inner.module.metadata().export2idx.get(name)?;
        let index = *index as usize;
        match &instance.exports[index] {
            Some(ext) => Some(ext.clone()),
            None => {
                let ext =
                    self._get_export(&mut store.0.arena, &inner.module.metadata().exports[index]);
                let instance = &mut store[self.0];
                instance.exports[index] = Some(ext.clone());
                Some(ext)
            }
        }
    }

    fn _get_export(&self, store: &mut StoreArena, item: &ExportItem) -> Extern {
        let instance = &mut store[self.0];
        let inner = unsafe { instance.instance.as_mut() };
        match item.ty {
            ExternalKind::Global => {
                if item.index < inner.offsets().import_global_count {
                    let ext = instance
                        .imports
                        .iter()
                        .filter(|i| matches!(i, Extern::Global(_)))
                        .nth(item.index as usize);
                    ext.unwrap().to_owned()
                } else {
                    let ty = &inner.offsets().globals[item.index as usize];
                    let global = match ty {
                        VMGlobal::Mut(g) => Global::from_raw(store, unsafe { inner.get_global(g) }),
                        VMGlobal::Const(g) => {
                            let g = VMGlobalInstance::new(
                                GlobalType::new(g.val.ty(), false.into()),
                                g.val.clone(),
                            )
                            .unwrap();
                            let id = Global::from_raw(store, g);
                            store.externs.push(ExternDefinedItem::Global(id.0.index));
                            id
                        }
                    };
                    Extern::Global(global)
                }
            }
            ExternalKind::Memory => {
                debug_assert_eq!(item.index, 0);
                let mem_vis = inner.offsets().memory.as_ref().unwrap().vis;
                if mem_vis == VMMemoryVisibility::Private {
                    let memory = inner.get_memory().unwrap();
                    let memory = memory.convert_to_import();
                    let id = Memory::from_raw(store, memory);
                    Extern::Memory(id)
                } else if let Some(ext) = instance
                    .imports
                    .iter()
                    .find(|e| matches!(e, Extern::Memory(_)))
                {
                    ext.to_owned()
                } else if mem_vis == VMMemoryVisibility::Shared {
                    let memory = inner.get_memory().unwrap();
                    Extern::Memory(Memory::from_raw(store, memory))
                } else {
                    panic!("Can't find memory export")
                }
            }
            ExternalKind::Table => {
                if item.index < inner.offsets().import_table_count {
                    let ext = instance
                        .imports
                        .iter()
                        .filter(|i| matches!(i, Extern::Table(_)))
                        .nth(item.index as usize);
                    ext.unwrap().to_owned()
                } else {
                    let ty = &inner.offsets().tables[item.index as usize];
                    let inst = unsafe { inner.get_table(ty) };
                    Extern::Table(Table::from_raw(store, inst))
                }
            }
            ExternalKind::Func => {
                if (item.index as usize) < inner.offsets().import_funcs.len() {
                    let ext = instance
                        .imports
                        .iter()
                        .filter(|i| matches!(i, Extern::Func(_)))
                        .nth(item.index as usize);
                    ext.unwrap().to_owned()
                } else {
                    let func = inner.get_func(item.index);
                    Extern::Func(Func::from_raw(store, StoredFuncRef::Wasm(func)))
                }
            }
            ExternalKind::Tag => todo!("wasm exception"),
        }
    }

    pub fn get_func(&self, store: impl AsContextMut, name: &str) -> Option<Func> {
        self.get_export(store, name).and_then(|e| e.into_func())
    }

    // TODO: typed func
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

    #[cfg(feature = "threads")]
    pub fn get_shared_memory(&self, store: impl AsContextMut, name: &str) -> Option<SharedMemory> {
        self.get_export(store, name)?.into_shared_memory()
    }

    pub fn get_global(&self, store: impl AsContextMut, name: &str) -> Option<Global> {
        self.get_export(store, name)?.into_global()
    }
}

pub struct InstanceHandle {
    pub instance: SendSyncPtr<InstanceInner>,
    pub imports: Vec<Extern>,
    pub exports: Vec<Option<Extern>>,
}

impl AsRef<InstanceInner> for InstanceHandle {
    fn as_ref(&self) -> &InstanceInner {
        unsafe { self.instance.as_ref() }
    }
}

impl AsMut<InstanceInner> for InstanceHandle {
    fn as_mut(&mut self) -> &mut InstanceInner {
        unsafe { self.instance.as_mut() }
    }
}
