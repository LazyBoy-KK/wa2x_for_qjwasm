// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{
    alloc::{alloc_zeroed, dealloc, handle_alloc_error, realloc, Layout},
    boxed::Box,
    collections::{BTreeMap, VecDeque},
    format,
    sync::Arc,
    vec::{self, Vec},
};
use core::{
    any::Any,
    ffi::c_void,
    fmt::Debug,
    hint::unreachable_unchecked,
    marker::PhantomData,
    mem::{align_of, offset_of, size_of},
    num::NonZeroU32,
    panic::RefUnwindSafe,
    ptr::{null, null_mut, NonNull},
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    time::Duration,
};
#[cfg(feature = "threads")]
use std::thread::Thread;

use super::send_sync_ptr::SendSyncPtr;
use crate::{
    builtin::TrapCode,
    engine::PAGE_SIZE,
    module::{
        DataKind, ElementKind, ImportFunc, ImportFuncLinkage, Module, Mutability, VMConstGlobal,
        VMGlobal, VMMemory, VMMemoryVisibility, VMOffsets, VMStoredGlobal, VMTable, Val, ValRaw,
        ValRawSize, V128,
    },
    *,
};

const MAGIC_ARRAY_CALL: usize = 0x1;

// repr(C) here to ensure vmctx is last field
#[repr(C)]
pub struct InstanceInner {
    pub(crate) module: Module,
    host_state: Box<dyn Any + Send + Sync>,

    // Don't delete this field even if rust support pointer provenance
    // We use this field to check whether a pointer is a `vmctx``
    // Bellow is note from wasmtime
    /// A pointer to the `vmctx` field at the end of the `Instance`.
    ///
    /// If you're looking at this a reasonable question would be "why do we need
    /// a pointer to ourselves?" because after all the pointer's value is
    /// trivially derivable from any `&Instance` pointer. The rationale for this
    /// field's existence is subtle, but it's required for correctness. The
    /// short version is "this makes miri happy".
    ///
    /// The long version of why this field exists is that the rules that MIRI
    /// uses to ensure pointers are used correctly have various conditions on
    /// them depend on how pointers are used. More specifically if `*mut T` is
    /// derived from `&mut T`, then that invalidates all prior pointers drived
    /// from the `&mut T`. This means that while we liberally want to re-acquire
    /// a `*mut VMContext` throughout the implementation of `Instance` the
    /// trivial way, a function `fn vmctx(&mut Instance) -> *mut VMContext`
    /// would effectively invalidate all prior `*mut VMContext` pointers
    /// acquired. The purpose of this field is to serve as a sort of
    /// source-of-truth for where `*mut VMContext` pointers come from.
    ///
    /// This field is initialized when the `Instance` is created with the
    /// original allocation's pointer. That means that the provenance of this
    /// pointer contains the entire allocation (both instance and `VMContext`).
    /// This provenance bit is then "carried through" where `fn vmctx` will base
    /// all returned pointers on this pointer itself. This provides the means of
    /// never invalidating this pointer throughout MIRI and additionally being
    /// able to still temporarily have `&mut Instance` methods and such.
    ///
    /// It's important to note, though, that this is not here purely for MIRI.
    /// The careful construction of the `fn vmctx` method has ramifications on
    /// the LLVM IR generated, for example. A historical CVE on Wasmtime,
    /// GHSA-ch89-5g45-qwc7, was caused due to relying on undefined behavior. By
    /// deriving VMContext pointers from this pointer it specifically hints to
    /// LLVM that trickery is afoot and it properly informs `noalias` and such
    /// annotations and analysis. More-or-less this pointer is actually loaded
    /// in LLVM IR which helps defeat otherwise present aliasing optimizations,
    /// which we want, since writes to this should basically never be optimized
    /// out.
    ///
    /// As a final note it's worth pointing out that the machine code generated
    /// for accessing `fn vmctx` is still as one would expect. This member isn't
    /// actually ever loaded at runtime (or at least shouldn't be). Perhaps in
    /// the future if the memory consumption of this field is a problem we could
    /// shrink it slightly, but for now one extra pointer per wasm instance
    /// seems not too bad.
    vmctx_self_reference: SendSyncPtr<VMContext>,

    /// Additional context used by compiled wasm code. This field is last, and
    /// represents a dynamically-sized array that extends beyond the nominal
    /// end of the struct (similar to a flexible array member).
    vmctx: VMContext,
}

impl InstanceInner {
    /// This function will panic if OOM
    pub fn new(module: Module) -> NonNull<InstanceInner> {
        let layout = Self::vmctx_layout(module.offsets());
        unsafe {
            let ptr = alloc_zeroed(layout);
            if ptr.is_null() {
                handle_alloc_error(layout)
            }
            Self::new_in(module, ptr)
        }
    }

    /// # Safety
    /// The pointer must valid and alloced by `InstanceInner::new`
    /// User should call `drop_manually` if `init_vmctx` is called
    pub unsafe fn dealloc(instance: *mut Self) {
        let layout = {
            let instance = instance.as_ref().unwrap_unchecked();
            Self::vmctx_layout(instance.offsets())
        };
        core::ptr::drop_in_place(instance);
        dealloc(instance.cast(), layout)
    }

    /// create instance in given address
    ///
    /// # Safety
    /// this pointer must be valid and have the same layout from
    /// Self::alloc_layout
    ///
    /// the vmctx zone must fill with zero
    pub unsafe fn new_in(module: Module, ptr: *mut u8) -> NonNull<InstanceInner> {
        let vmctx_ptr = ptr.add(size_of::<InstanceInner>()).cast::<VMContext>();
        let ptr = ptr.cast::<InstanceInner>();
        ptr.write(InstanceInner {
            module,
            host_state: Box::new(()),
            vmctx_self_reference: SendSyncPtr::new(NonNull::new(vmctx_ptr).unwrap()),
            vmctx: VMContext {
                _maker: core::marker::PhantomPinned,
            },
        });
        NonNull::new(ptr).unwrap()
    }

    /// Converts the provided `*mut VMContext` to an `Instance` pointer and runs
    /// the provided closure with the instance.
    ///
    /// This method will move the `vmctx` pointer backwards to point to the
    /// original `Instance` that precedes it. The closure is provided a
    /// temporary version of the `Instance` pointer with a constrained lifetime
    /// to the closure to ensure it doesn't accidentally escape.
    ///
    /// # Safety
    ///
    /// Callers must validate that the `vmctx` pointer is a valid allocation
    /// and that it's valid to acquire `&mut Instance` at this time. For example
    /// this can't be called twice on the same `VMContext` to get two active
    /// pointers to the same `Instance`.
    pub unsafe fn from_vmctx<R>(
        vmctx: *mut VMContext,
        f: impl FnOnce(&mut InstanceInner) -> R,
    ) -> R {
        let ptr = vmctx
            .cast::<u8>()
            .sub(core::mem::size_of::<InstanceInner>())
            .cast::<InstanceInner>();
        f(&mut *ptr)
    }

    pub unsafe fn is_vmctx(ctx: *mut ()) -> bool {
        let ptr = ctx
            .cast::<u8>()
            .sub(core::mem::size_of::<usize>())
            .cast::<usize>();
        ptr.read() == ctx as usize
    }

    /// Return a reference to the vmctx used by compiled wasm code.
    #[inline]
    pub fn vmctx(&self) -> *mut VMContext {
        use sptr::Strict;
        // The definition of this method is subtle but intentional. The goal
        // here is that effectively this should return `&mut self.vmctx`, but
        // it's not quite so simple. Some more documentation is available on the
        // `vmctx_self_reference` field, but the general idea is that we're
        // creating a pointer to return with proper provenance. Provenance is
        // still in the works in Rust at the time of this writing but the load
        // of the `self.vmctx_self_reference` field is important here as it
        // affects how LLVM thinks about aliasing with respect to the returned
        // pointer.
        //
        // The intention of this method is to codegen to machine code as `&mut
        // self.vmctx`, however. While it doesn't show up like this in LLVM IR
        // (there's an actual load of the field) it does look like that by the
        // time the backend runs. (that's magic to me, the backend removing
        // loads...)
        //
        // As a final minor note, strict provenance APIs are not stable on Rust
        // today so the `sptr` crate is used. This crate provides the extension
        // trait `Strict` but the method names conflict with the nightly methods
        // so a different syntax is used to invoke methods here.
        let addr = core::ptr::addr_of!(self.vmctx);
        Strict::with_addr(self.vmctx_self_reference.as_ptr(), Strict::addr(addr))
    }

    /// Helper function to access various locations offset from our `*mut
    /// VMContext` object.
    ///
    /// # Safety
    ///
    /// This method is unsafe because the `offset` must be within bounds of the
    /// `VMContext` object trailing this instance.
    pub unsafe fn vmctx_plus_offset<T>(&self, offset: u32) -> *const T {
        self.vmctx()
            .cast::<u8>()
            .add(usize::try_from(offset).unwrap())
            .cast()
    }

    /// Dual of `vmctx_plus_offset`, but for mutability.
    pub unsafe fn vmctx_plus_offset_mut<T>(&mut self, offset: u32) -> *mut T {
        self.vmctx()
            .cast::<u8>()
            .add(usize::try_from(offset).unwrap())
            .cast()
    }

    #[inline]
    pub fn engine(&self) -> Engine {
        self.module.engine()
    }

    #[inline]
    pub fn module(&self) -> Module {
        self.module.clone()
    }

    #[inline]
    pub fn offsets(&self) -> &VMOffsets {
        self.module.offsets()
    }

    #[inline]
    pub fn set_host_state(&mut self, host_state: Box<dyn Any + Send + Sync>) {
        self.host_state = host_state
    }

    #[inline]
    pub fn host_state<'a, T: 'static>(&'a self) -> Option<&'a T> {
        let host_state: &'a dyn Any = &*self.host_state;
        host_state.downcast_ref::<T>()
    }

    pub fn vmctx_layout(offsets: &VMOffsets) -> Layout {
        let size = size_of::<InstanceInner>()
            .checked_add(offsets.size.get())
            .unwrap();
        let align = align_of::<Self>();
        Layout::from_size_align(size, align).unwrap()
    }

    pub fn get_memory(&self) -> Option<VMMemoryInstance> {
        let mem = self.offsets().memory.as_ref()?;
        // memory_base is alaways at offset 0
        // but mem.page_num is depend on the size of usize
        debug_assert_eq!(mem.memory_base, 0);
        let base_ptr: *const *const u8 = unsafe { self.vmctx_plus_offset(0) };
        let base: *const u8 = unsafe { base_ptr.read() };
        let raw = match mem.vis {
            VMMemoryVisibility::Private => {
                let page_num: *const VMMemoryInner =
                    unsafe { self.vmctx_plus_offset(mem.page_num) };
                VMRawMemoryInstance::Defined(VMStoredMemoryInstance {
                    base,
                    page_num: page_num.cast_mut(),
                })
            }
            VMMemoryVisibility::Import => {
                let page_num: *const *mut VMMemoryInner =
                    unsafe { self.vmctx_plus_offset(mem.page_num) };
                VMRawMemoryInstance::Import(VMStoredMemoryInstance {
                    base,
                    page_num: unsafe { page_num.read() },
                })
            }
            VMMemoryVisibility::Shared => {
                let inner: *const *const VMSharedMemoryInner =
                    unsafe { self.vmctx_plus_offset(mem.page_num) };
                let inner = unsafe { inner.read() };
                let inner = unsafe { Arc::from_raw(inner) };
                let inner_clone = Arc::clone(&inner);
                let _ = Arc::into_raw(inner);
                VMRawMemoryInstance::Shared(VMSharedMemoryInstance {
                    base,
                    inner: inner_clone,
                })
            }
        };
        Some(VMMemoryInstance {
            raw,
            initial: mem.initial,
        })
    }

    pub fn get_shared_memory_inner(&self) -> Option<&VMSharedMemoryInner> {
        let mem = self.offsets().memory.as_ref()?;
        if mem.vis == VMMemoryVisibility::Shared {
            unsafe {
                let inner: *const *const VMSharedMemoryInner = self.vmctx_plus_offset(mem.page_num);
                inner.read().as_ref()
            }
        } else {
            None
        }
    }

    pub unsafe fn get_global(&self, global: &VMStoredGlobal) -> VMGlobalInstance {
        let ptr = if global.indirect {
            let ptr: *const *mut u8 = self.vmctx_plus_offset(global.offset);
            ptr.read()
        } else {
            let ptr: *const u8 = self.vmctx_plus_offset(global.offset);
            ptr.cast_mut()
        };
        VMGlobalInstance {
            ptr,
            ty: GlobalType::new(global.ty, module::Mutability::from(global.mutable)),
        }
    }

    pub unsafe fn get_table(&self, table: &VMTable) -> VMTableInstance {
        let raw = match table.ty {
            RefType::FUNCREF => {
                if table.indirect {
                    let ptr_ptr: *const *mut VMFuncRef = self.vmctx_plus_offset(table.index);
                    let len_ptr: *const *mut VMIndirectTableVec =
                        self.vmctx_plus_offset(table.len_ptr);
                    let ptr = ptr_ptr.read();
                    let len_cap = len_ptr.read();
                    VMRawTableInstance::FuncRefIndirect(VMIndirectTableInstance { ptr, len_cap })
                } else {
                    let ptr: *const VMFuncRef = self.vmctx_plus_offset(table.index);
                    VMRawTableInstance::FuncRefDirect(VMDirectTableInstance {
                        ptr: ptr.cast_mut(),
                        len: table.initial,
                    })
                }
            }
            RefType::EXTERNREF => {
                if table.indirect {
                    let ptr_ptr: *const *mut VMExternRef = self.vmctx_plus_offset(table.index);
                    let len_ptr: *const *mut VMIndirectTableVec =
                        self.vmctx_plus_offset(table.len_ptr);
                    let ptr = ptr_ptr.read();
                    let len_cap = len_ptr.read();
                    VMRawTableInstance::ExternRefIndirect(VMIndirectTableInstance { ptr, len_cap })
                } else {
                    let ptr: *const VMExternRef = self.vmctx_plus_offset(table.index);
                    VMRawTableInstance::ExternRefDirect(VMDirectTableInstance {
                        ptr: ptr.cast_mut(),
                        len: table.initial,
                    })
                }
            }
            r => todo!("unsupported table type: {:?}", r),
        };
        VMTableInstance {
            raw,
            initial: table.initial,
            maximum: table.maximum,
        }
    }

    pub fn get_func(&self, index: u32) -> VMFuncRef {
        let import_func_count = self.offsets().import_funcs.len();
        if index < import_func_count as u32 {
            let import_func = &self.offsets().import_funcs[index as usize];
            unsafe {
                match import_func.linkage {
                    ImportFuncLinkage::Address => {
                        let addr: *const *const c_void = self.vmctx_plus_offset(import_func.offset);
                        let addr = addr.read();
                        VMFuncRef {
                            native_call: addr,
                            vmctx: self.vmctx(),
                            type_index: import_func.type_index,
                            offset: import_func.offset,
                            caller: self.vmctx(),
                        }
                    }
                    ImportFuncLinkage::FuncRef => {
                        let ptr: *const VMFuncRef = self.vmctx_plus_offset(import_func.offset);
                        ptr.read()
                    }
                }
            }
        } else {
            let defined_index = index as usize - import_func_count;
            let func = &self.module.metadata().funcs[defined_index];
            VMFuncRef {
                native_call: func.addr.as_ptr(),
                vmctx: self.vmctx(),
                type_index: func.type_index,
                offset: 0, // FIXME: load from maps
                caller: self.vmctx(),
            }
        }
    }

    /// initialize external memory:
    ///
    /// import memory: mem.vis == VMMemoryVisibility::Import
    /// shared memory: mem.vis == VMMemoryVisibility::Shared (shared memory must
    /// import to work)
    ///
    /// possible source:
    /// 1. exported and defined in vmctx. note that most module export its
    ///    memory.
    /// 2. external managed. e.g. shared memory.
    pub unsafe fn init_import_memory(&mut self, ty: &VMMemory, memory: &VMRawMemoryInstance) {
        match ty.vis {
            VMMemoryVisibility::Private => unreachable!(),
            VMMemoryVisibility::Import => {
                let mem = match memory {
                    VMRawMemoryInstance::Import(mem) => mem,
                    _ => unreachable!(),
                };
                let base_ptr: *mut *const u8 =
                    unsafe { self.vmctx_plus_offset_mut(ty.memory_base) };
                let page_num: *mut *mut VMMemoryInner =
                    unsafe { self.vmctx_plus_offset_mut(ty.page_num) };
                base_ptr.write(mem.base);
                page_num.write(mem.page_num)
            }
            VMMemoryVisibility::Shared => {
                let mem = match memory {
                    VMRawMemoryInstance::Shared(mem) => mem,
                    _ => unreachable!(),
                };
                let base_ptr: *mut *const u8 =
                    unsafe { self.vmctx_plus_offset_mut(ty.memory_base) };
                let inner: *mut *const VMSharedMemoryInner =
                    unsafe { self.vmctx_plus_offset_mut(ty.page_num) };
                base_ptr.write(mem.base);
                let inner_ptr = Arc::into_raw(mem.inner.clone());
                inner.write(inner_ptr)
            }
        }
    }

    /// initialize import global:
    ///
    /// import mutable global: index < import_global_count (indirect)
    /// import const global: index < import_global_count (direct)
    ///
    /// possible source:
    /// 1. exported and defined in vmctx
    /// 2. external managed
    /// 3. const value from somewhere
    pub unsafe fn init_import_global(&mut self, ty: &VMStoredGlobal, global: &VMGlobalInstance) {
        if ty.indirect {
            let ptr: *mut *mut u8 = self.vmctx_plus_offset_mut(ty.offset);
            ptr.write(global.ptr)
        } else {
            // const import
            let val = global.get();
            let ptr: *mut u8 = self.vmctx_plus_offset_mut(ty.offset);
            VMGlobalInstance::write_raw(ptr, val)
        }
    }

    /// initialize import table:
    ///
    /// import table: index < import_table_count (alaways indirect)
    ///
    /// possible source:
    /// 1. exported and defined in vmctx
    /// 2. external managed
    pub unsafe fn init_import_table<T: TableItem>(
        &mut self,
        ty: &VMTable,
        table: &VMIndirectTableInstance<T>,
    ) {
        debug_assert!(ty.indirect);
        let ptr_ptr: *mut *mut T = self.vmctx_plus_offset_mut(ty.index);
        let len_ptr: *mut *mut VMIndirectTableVec = self.vmctx_plus_offset_mut(ty.len_ptr);
        ptr_ptr.write(table.ptr);
        len_ptr.write(table.len_cap);
    }

    /// initialize import function:
    ///
    /// this function don't check type or abi.
    pub unsafe fn init_import_func(&mut self, ty: &ImportFunc, func: VMFuncRef) {
        debug_assert_eq!(ty.type_index, func.type_index);
        match ty.linkage {
            ImportFuncLinkage::Address => {
                debug_assert_eq!(self.vmctx(), func.vmctx);
                debug_assert_eq!(self.vmctx(), func.caller);
                let addr: *mut *const c_void = self.vmctx_plus_offset_mut(ty.offset);
                addr.write(func.native_call)
            }
            ImportFuncLinkage::FuncRef => {
                let addr: *mut VMFuncRef = self.vmctx_plus_offset_mut(ty.offset);
                addr.write(func)
            }
        }
    }

    /// this function don't initialize import item, those should be initilized by
    /// `init_import_*` **before** call this function.
    pub unsafe fn init_vmctx(&mut self) -> Result<()> {
        let module = self.module.clone();
        // initialize defined memory
        if let Some(mem) = &module.offsets().memory {
            match mem.vis {
                VMMemoryVisibility::Private => {
                    let initial = mem.initial;
                    let base = module.engine().setup_memory(initial)?;
                    let base_ptr: *mut *mut u8 =
                        unsafe { self.vmctx_plus_offset_mut(mem.memory_base) };
                    let page_num: *mut u32 = unsafe { self.vmctx_plus_offset_mut(mem.page_num) };
                    let maximum_ptr: *mut Option<NonZeroU32> =
                        unsafe { self.vmctx_plus_offset_mut(mem.maximum_offset) };
                    base_ptr.write(base);
                    page_num.write(initial);
                    maximum_ptr.write(mem.maximum);
                }
                VMMemoryVisibility::Shared => {
                    let initial = mem.initial;
                    let maximum = mem.maximum;
                    let base = module.engine().setup_memory(initial)?;
                    let inner = Arc::new(VMSharedMemoryInner::new(initial, maximum));
                    let inner = Arc::into_raw(inner);
                    let base_ptr: *mut *mut u8 =
                        unsafe { self.vmctx_plus_offset_mut(mem.memory_base) };
                    let inner_ptr: *mut *const VMSharedMemoryInner =
                        unsafe { self.vmctx_plus_offset_mut(mem.page_num) };
                    base_ptr.write(base);
                    inner_ptr.write(inner);
                }
                VMMemoryVisibility::Import => {}
            }
        }
        // initialize defined indirect table
        // direct table is initialized by element segments
        for table in module
            .offsets()
            .tables
            .iter()
            .skip(module.offsets().import_table_count as usize)
        {
            match table.ty {
                RefType::FUNCREF => {
                    if table.indirect {
                        let raw = VMIndirectTableInstance::from_vec(vec![
                            VMFuncRef::null();
                            table.initial as usize
                        ]);
                        let ptr_ptr: *mut *mut VMFuncRef = self.vmctx_plus_offset_mut(table.index);
                        let len_ptr: *mut *mut VMIndirectTableVec =
                            self.vmctx_plus_offset_mut(table.len_ptr);
                        ptr_ptr.write(raw.ptr);
                        len_ptr.write(raw.len_cap);
                    } else {
                        let ptr: *mut VMFuncRef = self.vmctx_plus_offset_mut(table.index);
                        let len = table.initial as usize;
                        let array = core::slice::from_raw_parts_mut(ptr, len);
                        for func in array {
                            func.type_index = u32::MAX;
                        }
                    }
                }
                RefType::EXTERNREF => {
                    if table.indirect {
                        let raw = VMIndirectTableInstance::from_vec(vec![
                            VMExternRef(None);
                            table.initial as usize
                        ]);
                        let ptr_ptr: *mut *mut VMExternRef =
                            self.vmctx_plus_offset_mut(table.index);
                        let len_ptr: *mut *mut VMIndirectTableVec =
                            self.vmctx_plus_offset_mut(table.len_ptr);
                        ptr_ptr.write(raw.ptr);
                        len_ptr.write(raw.len_cap);
                    }
                }
                r => todo!("unsupported table type: {:?}", r),
            }
        }
        #[cfg(feature = "softmmu")]
        {
            #[cfg(feature = "softmmu_64bit_pte")]
            if let Some(softmmu_offset) = module.offsets().memory.as_ref().map(|m| m.softmmu) {
                let memory = self.get_memory().unwrap();
                let softmmu = self.vmctx_plus_offset_mut::<u64>(softmmu_offset);
                let softmmu = core::slice::from_raw_parts_mut(softmmu, memory.size() as usize);
                let memory_base = memory.data_ptr() as u64;
                // FIXME: remove this if align is fixed
                if memory_base % 0x10000 != 0 {
                    panic!("memory is not aligned to 64K")
                }
                softmmu.fill(memory_base >> 16)
            }
            #[cfg(feature = "softmmu_32bit_pte")]
            if let Some(softmmu_offset) = module.offsets().memory.as_ref().map(|m| m.softmmu) {
                let memory = self.get_memory().unwrap();
                let softmmu = self.vmctx_plus_offset_mut::<u16>(softmmu_offset);
                let softmmu = core::slice::from_raw_parts_mut(softmmu, memory.size() as usize);
                let memory_base = memory.data_ptr() as usize;
                // FIXME: remove this if align is fixed
                if memory_base % 0x10000 != 0 {
                    panic!("memory is not aligned to 64K")
                }
                let memory_hi16 = memory_base >> 16;
                if memory_hi16 > 0x10000 {
                    panic!("memory can't fit to low 4G: {:0x?}", memory_base)
                }
                softmmu.fill(memory_hi16 as u16)
            }
        }
        if let Some(init) = module.metadata().init {
            let func: extern "C-unwind" fn(*mut VMContext) = unsafe { core::mem::transmute(init) };
            let vmctx = self.vmctx();
            crate::catch_unwind(vmctx, || func(vmctx))?;
        }
        Ok(())
    }

    pub unsafe fn start(&mut self) -> Result<()> {
        // run start function
        if let Some(start) = self.module.metadata().start_func {
            let func = self.get_func(start);
            let addr = func.native_call;
            let vmctx = func.vmctx;
            let func: extern "C-unwind" fn(*mut VMContext) = unsafe { core::mem::transmute(addr) };
            crate::catch_unwind(vmctx, || func(vmctx))?;
        }
        Ok(())
    }

    /// drop memory alloced in init_vmctx
    // keep sync with init_vmctx
    // note that init_vmctx may failed, so some pointer/value maybe null/not initialized.
    pub unsafe fn drop_manually(&mut self) {
        let offsets = self.module.offsets();
        // drop defined/shared memory
        if let Some(mem) = &offsets.memory {
            match mem.vis {
                VMMemoryVisibility::Private => {
                    let base = self.vmctx_plus_offset::<*mut u8>(mem.memory_base).read();
                    let page_num = self.vmctx_plus_offset::<u32>(mem.page_num).read();
                    if !base.is_null() {
                        self.engine().drop_memory(base, page_num)
                    }
                }
                VMMemoryVisibility::Shared => {
                    let base = self.vmctx_plus_offset::<*mut u8>(mem.memory_base).read();
                    let inner = self
                        .vmctx_plus_offset::<*const VMSharedMemoryInner>(mem.page_num)
                        .read();
                    let inner = Arc::from_raw(inner);
                    let mut mem = VMSharedMemoryInstance { base, inner };
                    mem.drop_manually(&self.engine())
                }
                // drop in store
                VMMemoryVisibility::Import => {}
            }
        }
        // drop defined indirect table
        for table in offsets
            .tables
            .iter()
            .skip(offsets.import_table_count as usize)
        {
            if table.indirect {
                let ptr = self.vmctx_plus_offset::<*mut VMFuncRef>(table.index).read();
                if !ptr.is_null() {
                    let len_cap = self
                        .vmctx_plus_offset::<*mut VMIndirectTableVec>(table.len_ptr)
                        .read();
                    let mut table = VMIndirectTableInstance { ptr, len_cap };
                    table.drop_manually();
                }
            }
        }
    }

    pub unsafe fn init_memory(
        &mut self,
        data_index: u32,
        len: u32,
        src_offset: u32,
        dst_offset: u32,
    ) -> Result<()> {
        // the data is dropped
        if data_index == u32::MAX {
            if len == 0 && src_offset == 0 {
                return Ok(());
            } else {
                return Err(Box::new(Error::Trap {
                    reason: TrapEnum::MemoryOutOfBounds,
                }));
            }
        }
        let module = self.module.clone();
        let mut memory = self.get_memory().unwrap();
        let data = &module.metadata().datas[data_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        if src_offset + len > data.data.len() || dst_offset + len > memory.data_size() {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::MemoryOutOfBounds,
            }));
        }
        let src = &data.data[src_offset..src_offset + len];
        memory.write_unchecked(dst_offset, src);
        Ok(())
    }

    pub unsafe fn init_table(
        &mut self,
        elem_index: u32,
        table: u32,
        len: u32,
        src_offset: u32,
        dst_offset: u32,
    ) -> Result<()> {
        // the elem is dropped
        if elem_index == u32::MAX {
            if len == 0 && src_offset == 0 {
                return Ok(());
            } else {
                return Err(Box::new(Error::Trap {
                    reason: TrapEnum::TableOutOfBounds,
                }));
            }
        }
        let module = self.module.clone();
        let table = &module.offsets().tables[table as usize];
        let elem = &module.metadata().elems[elem_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        let table_inst = self.get_table(table);
        if src_offset + len > elem.items.len() || dst_offset + len > table_inst.size() as usize {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::TableOutOfBounds,
            }));
        }
        if table_inst.raw.is_funcref() {
            let src = &elem.items[src_offset..src_offset + len];
            let dst_ptr = table_inst.raw.func_ptr().add(dst_offset);
            let dst = core::slice::from_raw_parts_mut(dst_ptr, len);
            let import_func_len = module.offsets().import_funcs.len();
            let defined_func_len = module.metadata().funcs.len();
            for idx in 0..len {
                let funcidx = src[idx];
                if funcidx == u32::MAX {
                    dst[idx] = VMFuncRef::null();
                } else if (funcidx as usize) < import_func_len + defined_func_len {
                    dst[idx] = self.get_func(funcidx);
                } else {
                    return Err(Box::new(Error::Trap {
                        reason: TrapEnum::TableOutOfBounds,
                    }));
                }
            }
        } else {
            // todo!("init externref elem")
            // TODO: extenref init elem
        }
        Ok(())
    }

    #[cfg(feature = "softmmu")]
    pub unsafe fn grow_softmmu(&mut self, old: u32, new: u32) {
        let softmmu_offset = self.offsets().memory.as_ref().unwrap().softmmu;
        #[cfg(feature = "softmmu_64bit_pte")]
        {
            let softmmu = self.vmctx_plus_offset_mut::<u64>(softmmu_offset);
            let softmmu = core::slice::from_raw_parts_mut(softmmu, new as usize);
            let base = softmmu[0];
            softmmu[old as usize..].fill(base)
        }

        #[cfg(feature = "softmmu_32bit_pte")]
        {
            let softmmu = self.vmctx_plus_offset_mut::<u16>(softmmu_offset);
            let softmmu = core::slice::from_raw_parts_mut(softmmu, new as usize);
            let base = softmmu[0];
            softmmu[old as usize..].fill(base)
        }
    }
}

#[repr(C, align(16))]
pub struct VMContext {
    _maker: core::marker::PhantomPinned,
}

/// Global, point to anywhere
///
/// For direct global, the lifetime is associated to instance's vmctx.
/// For indirect global, the lifetime is associated to the Store it belong to.
#[derive(Debug)]
pub struct VMGlobalInstance {
    pub ptr: *mut u8,
    pub ty: GlobalType,
}

impl VMGlobalInstance {
    pub fn new(ty: GlobalType, val: Val) -> Result<VMGlobalInstance> {
        ensure!(val.ty() == ty.content(), TypeMismatchSnafu);
        let ptr = val.into_raw_boxed();
        Ok(Self { ptr, ty })
    }

    pub fn ty(&self) -> GlobalType {
        self.ty
    }

    pub fn type_check(&self, ty: &VMGlobal) -> Result<()> {
        if ty.ty() != self.ty.content()
            || ty.mutablity() != (self.ty.mutability() == Mutability::Var)
        {
            Err(Box::new(Error::IncompatibleImport))
        } else {
            Ok(())
        }
    }

    /// drop a VMGlobalInstance created from
    /// VMGlobalInstance::new/Val::into_boxed.
    pub unsafe fn drop_manually(&mut self) {
        Self::drop_raw(self.ty.content(), self.ptr)
    }

    pub unsafe fn drop_raw(ty: ValType, ptr: *mut u8) {
        // see Val::into_boxed
        match ty {
            ValType::I32 => drop(Box::from_raw(ptr as *mut i32)),
            ValType::I64 => drop(Box::from_raw(ptr as *mut i64)),
            ValType::F32 => drop(Box::from_raw(ptr as *mut f32)),
            ValType::F64 => drop(Box::from_raw(ptr as *mut f64)),
            ValType::V128 => drop(Box::from_raw(ptr as *mut V128)),
            ValType::Ref(ty) => {
                if ty == RefType::FUNCREF {
                    drop(Box::from_raw(ptr as *mut Option<NonNull<VMFuncRef>>))
                } else {
                    drop(Box::from_raw(ptr as *mut VMExternRef))
                }
            }
        }
    }

    pub fn get(&self) -> Val {
        unsafe {
            match self.ty.content() {
                ValType::I32 => Val::I32(self.ptr.cast::<i32>().read()),
                ValType::I64 => Val::I64(self.ptr.cast::<i64>().read()),
                ValType::F32 => Val::F32(self.ptr.cast::<f32>().read()),
                ValType::F64 => Val::F64(self.ptr.cast::<f64>().read()),
                ValType::V128 => Val::V128(self.ptr.cast::<V128>().read()),
                ValType::Ref(ty) => {
                    if ty == RefType::FUNCREF {
                        Val::FuncRef(self.ptr.cast::<Option<NonNull<VMFuncRef>>>().read())
                    } else {
                        Val::ExternRef(self.ptr.cast::<VMExternRef>().read().into())
                    }
                }
            }
        }
    }

    pub fn set(&mut self, val: Val) -> Result<()> {
        ensure!(val.ty() == self.ty.content(), TypeMismatchSnafu);
        ensure!(self.ty.mutability() == Mutability::Var, TypeMismatchSnafu);
        unsafe { Self::write_raw(self.ptr, val) }
        Ok(())
    }

    pub unsafe fn write_raw(ptr: *mut u8, val: Val) {
        match val.ty() {
            ValType::I32 => ptr.cast::<i32>().write(val.get_i32_unchecked()),
            ValType::I64 => ptr.cast::<i64>().write(val.get_i64_unchecked()),
            ValType::F32 => ptr.cast::<f32>().write(val.get_f32_unchecked()),
            ValType::F64 => ptr.cast::<f64>().write(val.get_f64_unchecked()),
            ValType::V128 => ptr.cast::<V128>().write(val.get_v128_unchecked()),
            ValType::Ref(ty) => {
                if ty == RefType::FUNCREF {
                    ptr.cast::<Option<NonNull<VMFuncRef>>>()
                        .write(val.get_func_unchecked())
                } else {
                    ptr.cast::<VMExternRef>()
                        .write(val.get_externref_unchecked().into())
                }
            }
        }
    }
}

pub struct VMMemoryInstance {
    /// base pointer and current size of this memory, in wasm pages.
    pub raw: VMRawMemoryInstance,

    /// Initial size of this memory, in wasm pages.
    pub initial: u32,
}

impl VMMemoryInstance {
    pub fn new(engine: &Engine, ty: MemoryType) -> Result<Self> {
        let initial = ty.initial;
        let maximum: Option<NonZeroU32> = ty.maximum;
        let base = engine.setup_memory(initial)?;
        let raw = if ty.shared {
            VMRawMemoryInstance::Shared(VMSharedMemoryInstance {
                base,
                inner: Arc::new(VMSharedMemoryInner::new(initial, maximum)),
            })
        } else {
            VMRawMemoryInstance::Import(VMStoredMemoryInstance {
                base,
                page_num: Box::leak(Box::new(VMMemoryInner {
                    page_num: initial,
                    maximum: ty.maximum,
                })),
            })
        };
        Ok(Self { raw, initial })
    }

    pub fn ty(&self) -> MemoryType {
        MemoryType {
            shared: matches!(self.raw, VMRawMemoryInstance::Shared(_)),
            initial: self.initial,
            maximum: self.maximum(),
        }
    }

    pub fn type_check(&self, ty: &VMMemory) -> Result<()> {
        let ty_shared = ty.vis == VMMemoryVisibility::Shared;
        let self_shared = self.vis() == VMMemoryVisibility::Shared;
        if ty_shared != self_shared {
            return Err(Box::new(Error::IncompatibleImport));
        }
        if self.size() < ty.initial {
            return Err(Box::new(Error::IncompatibleImport));
        }
        if let Some(ty_max) = ty.maximum {
            if let Some(self_max) = self.maximum() {
                if self_max > ty_max {
                    return Err(Box::new(Error::IncompatibleImport));
                }
            } else {
                return Err(Box::new(Error::IncompatibleImport));
            }
        }
        Ok(())
    }

    pub fn vis(&self) -> VMMemoryVisibility {
        match self.raw {
            VMRawMemoryInstance::Defined(_) => VMMemoryVisibility::Private,
            VMRawMemoryInstance::Import(_) => VMMemoryVisibility::Import,
            VMRawMemoryInstance::Shared(_) => VMMemoryVisibility::Shared,
        }
    }

    pub fn read(&self, offset: usize, buffer: &mut [u8]) -> Result<()> {
        let ok = buffer
            .len()
            .checked_add(offset)
            .map(|offset| offset <= self.data_size())
            .unwrap_or(false);
        ensure!(
            ok,
            TrapSnafu {
                reason: TrapEnum::MemoryOutOfBounds
            }
        );
        unsafe { self.read_unchecked(offset, buffer) }
        Ok(())
    }

    pub unsafe fn read_unchecked(&self, offset: usize, buffer: &mut [u8]) {
        let src = unsafe { core::slice::from_raw_parts(self.data_ptr().add(offset), buffer.len()) };
        buffer.copy_from_slice(src);
    }

    pub fn write(&mut self, offset: usize, buffer: &[u8]) -> Result<()> {
        let ok = buffer
            .len()
            .checked_add(offset)
            .map(|offset| offset <= self.data_size())
            .unwrap_or(false);
        ensure!(
            ok,
            TrapSnafu {
                reason: TrapEnum::MemoryOutOfBounds
            }
        );
        unsafe { self.write_unchecked(offset, buffer) }
        Ok(())
    }

    pub unsafe fn write_unchecked(&mut self, offset: usize, buffer: &[u8]) {
        let dst =
            unsafe { core::slice::from_raw_parts_mut(self.data_ptr().add(offset), buffer.len()) };
        dst.copy_from_slice(buffer);
    }

    #[inline]
    pub unsafe fn grow(&self, engine: &Engine, delta: u32) -> Result<u32> {
        unsafe { engine.grow(self, delta) }
    }

    #[inline]
    pub fn data(&self) -> &'static [u8] {
        unsafe { core::slice::from_raw_parts(self.data_ptr(), self.data_size()) }
    }

    #[inline]
    pub fn data_mut(&mut self) -> &'static mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.data_ptr(), self.data_size()) }
    }

    #[inline]
    pub fn data_ptr(&self) -> *mut u8 {
        match &self.raw {
            VMRawMemoryInstance::Defined(d) => d.base.cast_mut(),
            VMRawMemoryInstance::Import(d) => d.base.cast_mut(),
            VMRawMemoryInstance::Shared(s) => s.base.cast_mut(),
        }
    }

    #[inline]
    pub fn data_size(&self) -> usize {
        self.size() as usize * PAGE_SIZE
    }

    #[inline]
    pub fn size(&self) -> u32 {
        match &self.raw {
            VMRawMemoryInstance::Defined(d) => unsafe { &*d.page_num }.page_num,
            VMRawMemoryInstance::Import(d) => unsafe { &*d.page_num }.page_num,
            VMRawMemoryInstance::Shared(s) => s.inner.page_num.load(Ordering::Acquire),
        }
    }

    pub(crate) fn maximum(&self) -> Option<NonZeroU32> {
        match &self.raw {
            VMRawMemoryInstance::Defined(d) => unsafe { &*d.page_num }.maximum,
            VMRawMemoryInstance::Import(d) => unsafe { &*d.page_num }.maximum,
            VMRawMemoryInstance::Shared(s) => s.inner.maximum,
        }
    }

    pub unsafe fn set_page_num(&self, size: u32) {
        match &self.raw {
            VMRawMemoryInstance::Defined(d) | VMRawMemoryInstance::Import(d) => {
                (*d.page_num).page_num = size;
            }
            VMRawMemoryInstance::Shared(s) => s.inner.page_num.store(size, Ordering::Release),
        }
    }

    pub(super) fn convert_to_import(mut self) -> Self {
        let mem = if let VMRawMemoryInstance::Defined(mem) = self.raw {
            mem
        } else {
            return self;
        };
        self.raw = VMRawMemoryInstance::Import(mem);
        self
    }

	pub unsafe fn convert_ref_to_import(&self) -> VMRawMemoryInstance {
        let mem = if let VMRawMemoryInstance::Defined(mem) = &self.raw {
            mem.clone()
        } else {
            return self.raw.clone();
        };
        VMRawMemoryInstance::Import(mem)
    }

    pub unsafe fn drop_manually(&mut self, engine: &Engine) {
        match &self.raw {
            VMRawMemoryInstance::Defined(mem) => {
                engine.drop_memory(mem.base.cast_mut(), (*mem.page_num).page_num);
            }
            VMRawMemoryInstance::Import(mem) => {
                let page_num = Box::from_raw(mem.page_num);
                engine.drop_memory(mem.base.cast_mut(), page_num.page_num);
            }
            VMRawMemoryInstance::Shared(mem) => {}
        }
    }

    #[deprecated = "use data instead"]
    pub unsafe fn get<T>(&self, ptr: MemPtr<T>) -> *mut T {
        let ptr = ptr.0 as usize;
        if ptr >= self.data_size() {
            crate::panic_any(TrapCode(TrapEnum::MemoryOutOfBounds as i32))
        }
        self.data_ptr().add(ptr) as _
    }

    #[deprecated = "use data instead"]
    pub unsafe fn set<T>(&self, ptr: MemPtr<T>, val: T) {
        let ptr = ptr.0 as usize;
        if ptr >= self.data_size() {
            crate::panic_any(TrapCode(TrapEnum::MemoryOutOfBounds as i32))
        }
        self.data_ptr().add(ptr).cast::<T>().write(val)
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct MemPtr<T>(u32, PhantomData<T>);

impl<T> MemPtr<T> {
    pub fn guest_addr(&self) -> u32 {
        self.0
    }

    pub fn new(addr: u32) -> Self {
        Self(addr, PhantomData)
    }
}

/// A pointer to Memory Instance
#[derive(Clone, Debug)]
pub enum VMRawMemoryInstance {
    /// Memory Instance for defined memory
    ///
    /// The lifetime is associated to instance's vmctx.
    Defined(VMStoredMemoryInstance),
    /// Memory Instance for import memory
    ///
    /// The lifetime is associated to the Store it belong to.
    Import(VMStoredMemoryInstance),
    /// Memory Instance for shared memory
    ///
    /// the lifetime is managed using atomic reference count on page_num
    Shared(VMSharedMemoryInstance),
}

/// Memory Instance for both defined and import memory
///
/// For defined memory, the lifetime is associated to instance's vmctx.
/// For import memory, the lifetime is associated to the Store it belong to.
/// It may create from another instance's memory or created by runtime.
#[derive(Clone, Debug)]
pub struct VMStoredMemoryInstance {
    /// the base address of this memory
    ///
    /// it's a constant for each memory instance,
    /// even after calling memory.grow
    pub base: *const u8,

    /// the pointer to the number of pages in this memory
    pub page_num: *mut VMMemoryInner,
}

#[repr(C)]
pub struct VMMemoryInner {
    /// the number of pages in this memory
    pub page_num: u32,

    /// Optional maximum size of this memory, in wasm pages.
    pub maximum: Option<NonZeroU32>,
}

/// Memory Instance for shared memory
///
/// the lifetime is managed using atomic reference count on page_num
#[derive(Clone, Debug)]
pub struct VMSharedMemoryInstance {
    /// the base address of this memory
    ///
    /// it's a constant for each memory instance,
    /// even after calling memory.grow
    pub base: *const u8,

    /// the shared data structure of memory instance
    pub inner: Arc<VMSharedMemoryInner>,
}

impl VMSharedMemoryInstance {
    pub unsafe fn drop_manually(&mut self, engine: &Engine) {
        let inner = core::mem::take(&mut self.inner);
        if let Some(inner) = Arc::into_inner(inner) {
            unsafe {
                engine.drop_memory(self.base.cast_mut(), inner.page_num.load(Ordering::SeqCst));
            }
        }
    }
}

#[repr(C)]
#[derive(Default)]
pub struct VMSharedMemoryInner {
    /// the arc pointer to the number of pages in this memory
    pub page_num: AtomicU32,

    /// Optional maximum size of this memory, in wasm pages.
    pub maximum: Option<NonZeroU32>,

    /// map from address to wait queue
    pub wait: spin::Mutex<BTreeMap<usize, VecDeque<Task>>>,
}

#[cfg(feature = "threads")]
pub struct Task {
    thread: Thread,
    /// whether woken up by other threads or timeout
    notified: SendSyncPtr<AtomicBool>,
}

impl core::fmt::Debug for VMSharedMemoryInner {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VMSharedMemoryInner")
            .field("page_num", &self.page_num.load(Ordering::SeqCst))
            .field("maximum", &self.maximum)
            .finish()
    }
}

impl VMSharedMemoryInner {
    fn new(initial: u32, maximum: Option<NonZeroU32>) -> Self {
        Self {
            page_num: AtomicU32::new(initial),
            maximum,
            wait: spin::Mutex::new(BTreeMap::new()),
        }
    }
}

impl VMSharedMemoryInner {
    #[cfg(feature = "threads")]
    pub fn atomic_notify(&self, addr: &AtomicU32, count: u32) -> u32 {
        if count == 0 {
            return 0;
        }
        let key = addr.as_ptr() as usize;
        let mut wait = self.wait.lock();
        let (count, empty) = if let Some(queue) = wait.get_mut(&key) {
            let mut n = 0;
            while let Some(task) = queue.pop_front() {
                unsafe { task.notified.as_ref() }.store(true, Ordering::Release);
                task.thread.unpark();
                n += 1;
                if n == count {
                    break;
                }
            }
            (n, queue.is_empty())
        } else {
            (0, false)
        };
        if empty {
            wait.remove(&key);
        }
        count
    }

    pub fn atomic_wait32(
        &self,
        addr: &AtomicU32,
        expected: u32,
        timeout: Option<Duration>,
    ) -> WaitResult {
        self.atomic_wait(
            addr.as_ptr() as usize,
            || addr.load(Ordering::SeqCst) == expected,
            timeout,
        )
    }

    pub fn atomic_wait64(
        &self,
        addr: &AtomicU64,
        expected: u64,
        timeout: Option<Duration>,
    ) -> WaitResult {
        self.atomic_wait(
            addr.as_ptr() as usize,
            || addr.load(Ordering::SeqCst) == expected,
            timeout,
        )
    }

    #[cfg(feature = "threads")]
    fn atomic_wait<F: Fn() -> bool>(
        &self,
        addr: usize,
        equal: F,
        timeout: Option<Duration>,
    ) -> WaitResult {
        let mut wait = self.wait.lock();
        if !equal() {
            return WaitResult::Mismatch;
        }
        let mut notified = AtomicBool::new(false);
        {
            let queue = wait.entry(addr).or_default();
            let task = Task {
                thread: std::thread::current(),
                notified: SendSyncPtr::new(NonNull::new(&mut notified).unwrap()),
            };
            queue.push_back(task);
        }
        if let Some(mut timeout) = timeout {
            let deadline = std::time::Instant::now() + timeout;
            loop {
                drop(wait);
                std::thread::park_timeout(timeout);
                wait = self.wait.lock();
                if notified.load(Ordering::Acquire) {
                    break WaitResult::Ok;
                }
                let now = std::time::Instant::now();
                if now >= deadline {
                    let current = std::thread::current().id();
                    let empty = if let Some(queue) = wait.get_mut(&addr) {
                        queue.retain(|t| t.thread.id() != current);
                        queue.is_empty()
                    } else {
                        false
                    };
                    if empty {
                        wait.remove(&addr);
                    }
                    break WaitResult::TimedOut;
                } else {
                    timeout = deadline - now;
                }
            }
        } else {
            loop {
                drop(wait);
                std::thread::park();
                wait = self.wait.lock();
                if notified.load(Ordering::Acquire) {
                    break;
                }
            }
            WaitResult::Ok
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaitResult {
    Ok = 0,
    Mismatch = 1,
    TimedOut = 2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct VMFuncRef {
    // ABI: pointer
    /// Pointer to function
    ///
    /// wasm function: Pointer to native aot code
    /// native call host function: ?
    /// array call host function: w2a trampoline
    pub native_call: *const c_void,
    // ABI: pointer
    /// Pointer to VMContext/VMArrayCallContext/VMNativeCallContext
    pub vmctx: *mut VMContext,
    // ABI: u32
    /// type index for this function.
    ///
    /// use u32::MAX as invalid value
    /// index is from caller's module
    pub type_index: u32,
    /// ABI: u32
    /// Offset of this funcref in caller's vmctx
    pub offset: u32,
    // ABI: pointer
    /// Pointer to caller's VMContext
    pub caller: *mut VMContext,
}

impl VMFuncRef {
    pub unsafe fn ty(&self) -> &'static FuncType {
        debug_assert!(!self.caller.is_null());
        let ptr = unsafe {
            InstanceInner::from_vmctx(self.caller, |inst| {
                &inst.module.metadata().func_types[self.type_index as usize] as *const FuncType
            })
        };
        ptr.as_ref().unwrap()
    }

	pub fn is_same_func(&self, funcref: &VMFuncRef) -> bool {
		self.caller == funcref.caller && self.offset == funcref.offset
	}

    pub fn type_check(&self, index: u32) -> Result<()> {
        if self.type_index != index {
            Err(Box::new(Error::IncompatibleImport))
        } else {
            Ok(())
        }
    }

    pub const fn null() -> Self {
        VMFuncRef {
            native_call: null(),
            vmctx: null_mut(),
            type_index: u32::MAX,
            offset: 0,
            caller: null_mut(),
        }
    }

    pub fn is_null(&self) -> bool {
        self.vmctx.is_null()
    }

    pub unsafe fn is_wasm_function(&self) -> bool {
        InstanceInner::is_vmctx(self.vmctx.cast())
    }

    pub unsafe fn is_array_call_function(&self) -> bool {
        VMArrayCallContext::is_vmctx(self.vmctx.cast())
    }

    pub unsafe fn call(&self, params: &[Val], results: &mut [Val]) -> Result<()> {
        let ty = self.ty();
        if params.len() != ty.params().len() || results.len() != ty.results().len() {
            return Err(Box::new(Error::TypeMismatch));
        }
        for (val, t) in params.iter().zip(ty.params()) {
            if val.ty() != *t {
                return Err(Box::new(Error::TypeMismatch));
            }
        }
        if InstanceInner::is_vmctx(self.vmctx.cast()) {
            self.call_unchecked(ty, params, results)?;
        } else if VMArrayCallContext::is_vmctx(self.vmctx.cast()) {
            // A array call function must be a import function
            // So it don't support to be called as native wasm function
            panic!("You can't call array call import without store")
        } else {
            unreachable!()
        }
        Ok(())
    }

    pub unsafe fn call_unchecked(
        &self,
        ty: &FuncType,
        params: &[Val],
        results: &mut [Val],
    ) -> Result<()> {
        let params_len: usize = params.iter().map(|t| t.size()).sum();
        let results_len = results.iter().map(|t| t.size()).sum();
        let len = params_len.max(results_len);
        let mut buf = Vec::with_capacity(len);
        for val in params {
            match val.ty() {
                ValType::V128 => {
                    let [low, high] = val.v128_into_raw();
                    buf.push(low);
                    buf.push(high)
                }
                _ => buf.push(val.into_raw()),
            }
        }
        buf.resize_with(len, || ValRaw::i32(0));

        let trampoline = InstanceInner::from_vmctx(self.vmctx, |inst| {
            inst.module.metadata().trampoline.a2w[self.type_index as usize]
        });
        let trampoline: unsafe extern "C-unwind" fn(*const VMFuncRef, *mut ValRaw) =
            core::mem::transmute(trampoline.unwrap());
        let buf_ptr = buf.as_mut_ptr();
        let vmctx = self.vmctx;
        crate::catch_unwind(vmctx, || unsafe { trampoline(self, buf_ptr) })?;

        let mut result = results.iter_mut();
        let mut buf = buf.iter();
        for ty in ty.results().iter() {
            match ty {
                ValType::V128 => {
                    let low = buf.next().unwrap_unchecked().v128half;
                    let high = buf.next().unwrap_unchecked().v128half;
                    *result.next().unwrap_unchecked() = Val::V128(V128::new(low, high));
                }
                _ => {
                    *result.next().unwrap_unchecked() = buf.next().unwrap_unchecked().get_val(*ty);
                }
            }
        }
        debug_assert!(result.next().is_none());
        Ok(())
    }

    pub fn drop_manually(&mut self) {
        unsafe {
            if self.is_array_call_function() {
                let _ = Box::from_raw(VMArrayCall::from_vmctx(self.vmctx.cast()));
            }
        }
    }
}

#[repr(C)]
pub struct VMArrayCall {
    // stored in store
    pub array_call: &'static (dyn Any + Send + Sync + 'static),
    padding: usize,
    magic: usize,
    pub ctx: VMArrayCallContext,
}

impl VMArrayCall {
    pub fn new(
        array_call: &'static (dyn Any + Send + Sync + 'static),
        ctx: VMArrayCallContext,
    ) -> Box<Self> {
        Box::new(Self {
            array_call,
            padding: 0,
            magic: MAGIC_ARRAY_CALL,
            ctx,
        })
    }

    pub fn into_vmctx(self: Box<Self>) -> *mut VMContext {
        let ptr = Box::leak(self);
        (&mut ptr.ctx) as *mut VMArrayCallContext as *mut VMContext
    }

    pub unsafe fn from_vmctx(vmctx: *mut VMArrayCallContext) -> *mut VMArrayCall {
        let offset = offset_of!(VMArrayCall, ctx);
        vmctx.cast::<u8>().sub(offset).cast::<VMArrayCall>()
    }
}

// keep align same as VMContext
#[derive(Debug, Clone)]
#[repr(C, align(16))]
pub struct VMArrayCallContext {
    // ABI: pointer
    /// Pointer to runtime side trampoline
    pub trampoline: NonNull<c_void>,
    // ABI: pointer
    /// Pointer to VMContext
    pub vmctx: *mut VMContext,
}

impl VMArrayCallContext {
    pub unsafe fn is_vmctx(ctx: *mut ()) -> bool {
        let ptr = ctx
            .cast::<u8>()
            .sub(core::mem::size_of::<usize>())
            .cast::<usize>();
        ptr.read() == MAGIC_ARRAY_CALL
    }
}

#[test]
fn test_ctx_offset_size_align() {
    assert_eq!(size_of::<Module>(), size_of::<usize>());
    assert_eq!(align_of::<Module>(), size_of::<usize>());
    assert_eq!(
        size_of::<Box<dyn Any + Send + Sync + RefUnwindSafe>>(),
        2 * size_of::<usize>()
    );
    assert_eq!(
        align_of::<Box<dyn Any + Send + Sync + RefUnwindSafe>>(),
        size_of::<usize>()
    );
    assert_eq!(size_of::<SendSyncPtr<VMContext>>(), size_of::<usize>());
    assert_eq!(align_of::<SendSyncPtr<VMContext>>(), size_of::<usize>());
    assert_eq!(
        offset_of!(InstanceInner, vmctx_self_reference) + size_of::<usize>(),
        offset_of!(InstanceInner, vmctx)
    );
    assert_eq!(
        offset_of!(VMArrayCall, magic) + size_of::<usize>(),
        offset_of!(VMArrayCall, ctx)
    );
}

#[derive(Debug)]
pub struct VMTableInstance {
    /// Raw Table Instance
    pub raw: VMRawTableInstance,
    /// Initial size of this table, in elements.
    pub initial: u32,
    /// Optional maximum size of the table, in elements.
    pub maximum: Option<NonZeroU32>,
}

#[derive(Debug)]
pub enum Ref {
    FuncRef(Option<NonNull<VMFuncRef>>),
    ExternRef(VMExternRef),
}

impl Ref {
    pub unsafe fn to_func(r: Option<NonNull<VMFuncRef>>) -> VMFuncRef {
        match r {
            Some(f) => f.read(),
            None => VMFuncRef::null(),
        }
    }
}

impl VMTableInstance {
    pub fn new(engine: &Engine, ty: TableType, init: Ref) -> Result<Self> {
        match init {
            Ref::FuncRef(init) => Self::new_func(engine, ty, unsafe { Ref::to_func(init) }),
            Ref::ExternRef(init) => Self::new_extern(engine, ty, init),
        }
    }

    pub fn new_func(engine: &Engine, ty: TableType, init: VMFuncRef) -> Result<Self> {
        if ty.element_type != RefType::FUNCREF {
            return Err(Box::new(Error::TypeMismatch));
        }
        let raw = vec![init; ty.initial as usize];
        Ok(VMTableInstance {
            raw: VMRawTableInstance::FuncRefIndirect(VMIndirectTableInstance::from_vec(raw)),
            initial: ty.initial,
            maximum: ty.maximum,
        })
    }

    pub fn new_extern(engine: &Engine, ty: TableType, init: VMExternRef) -> Result<Self> {
        if ty.element_type != RefType::EXTERNREF {
            return Err(Box::new(Error::TypeMismatch));
        }
        let raw = vec![init; ty.initial as usize];
        Ok(VMTableInstance {
            raw: VMRawTableInstance::ExternRefIndirect(VMIndirectTableInstance::from_vec(raw)),
            initial: ty.initial,
            maximum: ty.maximum,
        })
    }

    pub fn ty(&self) -> TableType {
        TableType {
            element_type: self.raw.ty(),
            initial: self.initial,
            maximum: self.maximum,
        }
    }

    pub fn type_check(&self, ty: &VMTable) -> Result<()> {
        if self.raw.ty() != ty.ty {
            return Err(Box::new(Error::IncompatibleImport));
        }
        if matches!(
            self.raw,
            VMRawTableInstance::FuncRefIndirect(_) | VMRawTableInstance::ExternRefIndirect(_)
        ) != ty.indirect
        {
            return Err(Box::new(Error::IncompatibleImport));
        }
        if self.initial < ty.initial {
            return Err(Box::new(Error::IncompatibleImport));
        }
        if let Some(ty_max) = ty.maximum {
            if let Some(self_max) = self.maximum {
                if self_max > ty_max {
                    return Err(Box::new(Error::IncompatibleImport));
                }
            } else {
                return Err(Box::new(Error::IncompatibleImport));
            }
        }
        Ok(())
    }

    pub fn get(&self, index: u32) -> Option<Ref> {
        if index < self.size() {
            let i = index as usize;
            let val = unsafe {
                if self.raw.is_funcref() {
                    // FIXME: the value is not stable after table.init/table.set
                    Ref::FuncRef(NonNull::new(self.raw.func_ptr().add(i)))
                } else {
                    Ref::ExternRef(self.raw.externref_ptr().add(i).read())
                }
            };
            Some(val)
        } else {
            None
        }
    }

    pub fn set(&mut self, index: u32, val: Ref) -> Result<()> {
        if index >= self.size() {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::TableOutOfBounds,
            }));
        }
        unsafe {
            match val {
                Ref::FuncRef(val) => {
                    if self.raw.is_funcref() {
                        let func = Ref::to_func(val);
                        self.set_func(index, func)
                    } else {
                        return Err(Box::new(Error::TypeMismatch));
                    }
                }
                Ref::ExternRef(val) => {
                    if self.raw.is_funcref() {
                        return Err(Box::new(Error::TypeMismatch));
                    } else {
                        self.set_externref(index, val);
                    }
                }
            }
        }
        Ok(())
    }

    /// Safty: the caller must ensure the index is valid and the table is FuncRef table
    pub unsafe fn set_func(&mut self, index: u32, val: VMFuncRef) {
        self.raw.func_ptr().add(index as usize).write(val)
    }

    /// Safty: the caller must ensure the index is valid and the table is ExternRef table
    pub unsafe fn set_externref(&mut self, index: u32, val: VMExternRef) {
        self.raw.externref_ptr().add(index as usize).write(val)
    }

    pub fn size(&self) -> u32 {
        self.raw.len()
    }

    pub fn grow(&mut self, delta: u32, init: Ref) -> Result<u32> {
        if let Some(max) = self.maximum {
            if self.size() as usize + delta as usize > max.get() as usize {
                return Error::table_overflow();
            }
        }
        match &mut self.raw {
            VMRawTableInstance::FuncRefIndirect(ref mut i) => {
                let init = match init {
                    Ref::FuncRef(val) => val,
                    Ref::ExternRef(_) => return Error::type_mismatch(),
                };
                let init = unsafe { Ref::to_func(init) };
                Ok(i.grow(delta, init))
            }
            VMRawTableInstance::ExternRefIndirect(ref mut i) => {
                let init = match init {
                    Ref::FuncRef(_) => return Error::type_mismatch(),
                    Ref::ExternRef(val) => val,
                };
                Ok(i.grow(delta, init))
            }
            _ => Error::table_overflow(),
        }
    }

    pub unsafe fn grow_func(&mut self, delta: u32, init: VMFuncRef) -> Result<u32> {
        match &mut self.raw {
            VMRawTableInstance::FuncRefIndirect(i) => Ok(i.grow(delta, init)),
            _ => unreachable_unchecked(),
        }
    }

    pub unsafe fn grow_externref(&mut self, delta: u32, init: VMExternRef) -> Result<u32> {
        match &mut self.raw {
            VMRawTableInstance::ExternRefIndirect(i) => Ok(i.grow(delta, init)),
            _ => unreachable_unchecked(),
        }
    }

    pub fn copy(&mut self, dst_index: u32, src: &Self, src_index: u32, len: u32) -> Result<()> {
        if self.raw.ty() != src.raw.ty() {
            return Err(Box::new(Error::TypeMismatch));
        }
        if self.raw.ptr() == src.raw.ptr() {
            return Err(Box::new(Error::InvalidValue));
        }
        if (self.size() as usize) < dst_index as usize + len as usize
            || (src.size() as usize) < src_index as usize + len as usize
        {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::TableOutOfBounds,
            }));
        }
        unsafe {
            if self.raw.is_funcref() {
                let dst = self.raw.func_ptr().add(dst_index as usize);
                let src = src.raw.func_ptr().add(src_index as usize);
                core::ptr::copy(src, dst, len as usize);
            } else {
                let dst = self.raw.externref_ptr().add(dst_index as usize);
                let src = src.raw.externref_ptr().add(src_index as usize);
                core::ptr::copy(src, dst, len as usize);
            }
        }
        Ok(())
    }

    pub fn fill(&mut self, dst: u32, val: Ref, len: u32) -> Result<()> {
        if (self.size() as usize) < dst as usize + len as usize {
            return Err(Box::new(Error::Trap {
                reason: TrapEnum::TableOutOfBounds,
            }));
        }
        match val {
            Ref::FuncRef(val) => {
                if self.raw.is_funcref() {
                    let func = unsafe { Ref::to_func(val) };
                    unsafe { self.fill_func(dst, func, len) }
                } else {
                    return Err(Box::new(Error::TypeMismatch));
                }
            }
            Ref::ExternRef(val) => {
                if self.raw.is_funcref() {
                    return Err(Box::new(Error::TypeMismatch));
                } else {
                    unsafe { self.fill_externref(dst, val, len) }
                }
            }
        }
        Ok(())
    }

    /// Safty: the caller must ensure the dst and len is valid and the table is FuncRef table
    pub unsafe fn fill_func(&self, dst: u32, val: VMFuncRef, len: u32) {
        let dst = self.raw.func_ptr().add(dst as usize);
        let slice = core::slice::from_raw_parts_mut(dst, len as usize);
        slice.fill(val);
    }

    /// Safty: the caller must ensure the dst and len is valid and the table is ExternRef table
    pub unsafe fn fill_externref(&self, dst: u32, val: VMExternRef, len: u32) {
        let dst = self.raw.externref_ptr().add(dst as usize);
        let slice = core::slice::from_raw_parts_mut(dst, len as usize);
        slice.fill(val);
    }

    pub unsafe fn drop_manually(&mut self) {
        self.raw.drop_manually()
    }
}

#[derive(Debug)]
pub enum VMRawTableInstance {
    /// Func Table Instance for defined non growable table
    ///
    /// the lifetime is associated to instance's vmctx
    FuncRefDirect(VMDirectTableInstance<VMFuncRef>),
    /// Func Table Instance for import or growable table
    ///
    /// the lifetime is associated to the Store it belong to.
    FuncRefIndirect(VMIndirectTableInstance<VMFuncRef>),
    /// ExternRef Table Instance for defined non growable table
    ///
    /// the lifetime is associated to instance's vmctx
    ExternRefDirect(VMDirectTableInstance<VMExternRef>),
    /// Func Table Instance for import or growable table
    ///
    /// the lifetime is associated to the Store it belong to.
    ExternRefIndirect(VMIndirectTableInstance<VMExternRef>),
}

impl VMRawTableInstance {
    pub fn is_funcref(&self) -> bool {
        matches!(self, Self::FuncRefDirect(_) | Self::FuncRefIndirect(_))
    }

    pub(crate) fn ptr(&self) -> *mut u8 {
        match self {
            Self::FuncRefDirect(d) => d.ptr.cast(),
            Self::FuncRefIndirect(i) => i.ptr.cast(),
            Self::ExternRefDirect(d) => d.ptr.cast(),
            Self::ExternRefIndirect(i) => i.ptr.cast(),
        }
    }

    pub(crate) fn func_ptr(&self) -> *mut VMFuncRef {
        match self {
            Self::FuncRefDirect(d) => d.ptr,
            Self::FuncRefIndirect(i) => i.ptr,
            Self::ExternRefDirect(_) | Self::ExternRefIndirect(_) => unreachable!(),
        }
    }

    pub(crate) fn externref_ptr(&self) -> *mut VMExternRef {
        match self {
            Self::ExternRefDirect(d) => d.ptr,
            Self::ExternRefIndirect(i) => i.ptr,
            Self::FuncRefDirect(_) | Self::FuncRefIndirect(_) => unreachable!(),
        }
    }

    pub fn len(&self) -> u32 {
        match self {
            Self::FuncRefDirect(d) => d.len,
            Self::ExternRefDirect(d) => d.len,
            Self::FuncRefIndirect(i) => i.len(),
            Self::ExternRefIndirect(i) => i.len(),
        }
    }

    pub unsafe fn drop_manually(&mut self) {
        match self {
            Self::FuncRefIndirect(table) => table.drop_manually(),
            Self::ExternRefIndirect(table) => table.drop_manually(),
            Self::FuncRefDirect(_) => {}
            Self::ExternRefDirect(_) => {}
        }
    }

    fn ty(&self) -> RefType {
        match self {
            Self::FuncRefDirect(_) | Self::FuncRefIndirect(_) => RefType::FUNCREF,
            Self::ExternRefDirect(_) | Self::ExternRefIndirect(_) => RefType::EXTERNREF,
        }
    }
}

pub trait TableItem: Clone {}

impl TableItem for VMFuncRef {}

impl TableItem for VMExternRef {}
/// Table Instance for defined non growable table
///
/// the lifetime is associated to instance's vmctx
#[derive(Debug, Clone)]
pub struct VMDirectTableInstance<T: TableItem> {
    pub ptr: *mut T,
    pub len: u32,
}

impl<T: TableItem> VMDirectTableInstance<T> {
    pub fn get(&self, index: u32) -> Option<T> {
        if index < self.len {
            Some(unsafe { self.ptr.add(index as usize).read() })
        } else {
            None
        }
    }

    pub fn set(&mut self, index: u32, val: T) -> Result<()> {
        if index < self.len {
            unsafe { self.ptr.add(index as usize).write(val) }
            Ok(())
        } else {
            Err(Box::new(Error::Trap {
                reason: TrapEnum::TableOutOfBounds,
            }))
        }
    }
}

// Ensure it's repr(C) and `len`` is first field, as it's read from AOT code
#[repr(C)]
#[derive(Debug, Clone)]
pub struct VMIndirectTableVec {
    pub len: u32,
    pub cap: u32,
}

#[derive(Debug, Clone)]
/// Table Instance for import or growable table
///
/// the lifetime is associated to the Store it belong to.
pub struct VMIndirectTableInstance<T: TableItem> {
    pub ptr: *mut T,
    pub len_cap: *mut VMIndirectTableVec,
}

impl<T: TableItem> VMIndirectTableInstance<T> {
    pub fn from_vec(table: Vec<T>) -> Self {
        let (ptr, len, cap) = table.into_raw_parts();
        let len_cap = Box::leak(Box::new(VMIndirectTableVec {
            len: len.try_into().unwrap(),
            cap: cap.try_into().unwrap(),
        }));
        VMIndirectTableInstance { ptr, len_cap }
    }

    pub fn grow(&mut self, delta: u32, init: T) -> u32 {
        unsafe {
            let mut len_cap = Box::from_raw(self.len_cap);
            let mut vec = Vec::from_raw_parts(self.ptr, len_cap.len as usize, len_cap.cap as usize);
            let old_len = len_cap.len;
            vec.extend(core::iter::repeat(init).take(delta as usize));
            let (ptr, len, cap) = vec.into_raw_parts();
            len_cap.len = len as u32;
            len_cap.cap = cap as u32;
            self.ptr = ptr;
            self.len_cap = Box::leak(len_cap);
            old_len
        }
    }

    #[inline(always)]
    pub fn into_vec(self) -> Vec<T> {
        unsafe {
            let len_cap = Box::from_raw(self.len_cap);
            Vec::from_raw_parts(self.ptr, len_cap.len as usize, len_cap.cap as usize)
        }
    }

    pub fn len(&self) -> u32 {
        unsafe { self.len_cap.read().len }
    }

    pub fn cap(&self) -> usize {
        unsafe { self.len_cap.read().cap as usize }
    }

    pub unsafe fn drop_manually(&mut self) {
        self.clone().into_vec();
    }
}
