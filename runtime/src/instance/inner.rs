// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{
    alloc::{alloc_zeroed, dealloc, handle_alloc_error, realloc, Layout},
    boxed::Box,
    format,
    sync::Arc,
};
use core::{
    any::Any,
    ffi::c_void,
    marker::PhantomData,
    mem::{align_of, size_of},
    num::NonZeroU32,
    panic::RefUnwindSafe,
    ptr::NonNull,
    sync::atomic::{AtomicU32, Ordering},
};

use super::send_sync_ptr::SendSyncPtr;
use crate::{
    engine::PAGE_SIZE,
    module::{
        DataKind, ElementKind, ImportFunc, Module, Mutability, Offset, VMGlobal, VMMemory,
        VMMemoryVisibility, VMOffsets, VMStoredGlobal, VMTable, Val,
    },
    *,
};

pub(crate) struct InstanceHandle {
    pub(crate) instance: SendSyncPtr<InstanceInner>,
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

// repr(C) here to ensure vmctx is last field
#[repr(C)]
pub struct InstanceInner {
    module: Module,
    host_state: Box<dyn Any + Send + Sync + RefUnwindSafe>,

    // 很显然, 我是不会写这么多英文的注释的, 下面的代码是来自wasmtime的.
    // Rust里处理Unsized struct很麻烦且容易出UB, 尤其是alias rule方面的问题.
    // 由于wasmtime出现过该问题导致的安全漏洞, 这里直接使用
    // wasmtime runtime的代码, 防止出现类似的安全漏洞. 最好代码保持同步.
    // 连Alex Crichton都搞不定的代码我们最好不要动.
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
    pub fn new(module: Module) -> Result<NonNull<InstanceInner>> {
        let layout = Self::vmctx_layout(module.offsets());
        unsafe {
            let ptr = alloc_zeroed(layout);
            if ptr.is_null() {
                handle_alloc_error(layout)
            }
            Self::new_in(module, ptr)
        }
    }

    pub unsafe fn drop_manually(&mut self) {
        if let Some(mem) = self.get_memory() {
            unsafe { self.engine().drop_memory(&mem) }
        }
        core::ptr::drop_in_place(self);

        let layout = Self::vmctx_layout(self.offsets());
        unsafe { dealloc(self as *mut _ as _, layout) }
    }

    /// start wasi preview1 command module
    // FIXME: remove this
    #[deprecated]
    #[cfg(feature = "std")]
    pub fn start(&mut self) -> Result<()> {
        let start = self
            .module
            .metadata()
            .exports
            .get("_start")
            .expect("_start not found");
        ensure!(
            start.ty == ExternalKind::Func,
            SymbolMissingSnafu {
                symbol: "_start".to_owned(),
                msg: "can't call _start"
            }
        );
        let index = start.index;
        let import_func_len = self.module.offsets().import_funcs.len();
        let addr = self.module.metadata().funcs[index as usize - import_func_len]
            .addr
            .unwrap();
        let func: extern "C-unwind" fn(*mut VMContext) = unsafe { core::mem::transmute(addr) };
        crate::catch_unwind(|| func(self.vmctx()))?;
        Ok(())
    }

    /// create instance in given address
    ///
    /// # Unsafety
    /// this pointer must be valid and have the same layout from
    /// Self::alloc_layout
    pub unsafe fn new_in(module: Module, ptr: *mut u8) -> Result<NonNull<InstanceInner>> {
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
        let inst = &mut *ptr;
        inst.init_vmctx()?;
        Ok(NonNull::new(ptr).unwrap())
    }

    /// Converts the provided `*mut VMContext` to an `Instance` pointer and runs
    /// the provided closure with the instance.
    ///
    /// This method will move the `vmctx` pointer backwards to point to the
    /// original `Instance` that precedes it. The closure is provided a
    /// temporary version of the `Instance` pointer with a constrained lifetime
    /// to the closure to ensure it doesn't accidentally escape.
    ///
    /// # Unsafety
    ///
    /// Callers must validate that the `vmctx` pointer is a valid allocation
    /// and that it's valid to acquire `&mut Instance` at this time. For example
    /// this can't be called twice on the same `VMContext` to get two active
    /// pointers to the same `Instance`.
    pub(crate) unsafe fn from_vmctx<R>(
        vmctx: *mut VMContext,
        f: impl FnOnce(&mut InstanceInner) -> R,
    ) -> R {
        let ptr = vmctx
            .cast::<u8>()
            .sub(core::mem::size_of::<InstanceInner>())
            .cast::<InstanceInner>();
        f(&mut *ptr)
    }

    /// Return a reference to the vmctx used by compiled wasm code.
    #[inline]
    pub(crate) fn vmctx(&self) -> *mut VMContext {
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
    unsafe fn vmctx_plus_offset<T>(&self, offset: u32) -> *const T {
        self.vmctx()
            .cast::<u8>()
            .add(usize::try_from(offset).unwrap())
            .cast()
    }

    /// Dual of `vmctx_plus_offset`, but for mutability.
    unsafe fn vmctx_plus_offset_mut<T>(&mut self, offset: u32) -> *mut T {
        self.vmctx()
            .cast::<u8>()
            .add(usize::try_from(offset).unwrap())
            .cast()
    }

    #[inline]
    pub fn engine(&mut self) -> Engine {
        self.module.engine()
    }

    #[inline]
    fn offsets(&self) -> &VMOffsets {
        &self.module.offsets()
    }

    #[inline]
    pub fn set_host_state(&mut self, host_state: Box<dyn Any + Send + Sync + RefUnwindSafe>) {
        self.host_state = host_state
    }

    #[inline]
    pub fn host_state<'a, T: 'static>(&'a self) -> Option<&'a T> {
        let host_state: &'a dyn Any = &*self.host_state;
        host_state.downcast_ref::<T>()
    }

    fn vmctx_layout(offsets: &VMOffsets) -> Layout {
        let size = size_of::<InstanceInner>()
            .checked_add(offsets.size.get())
            .unwrap();
        let align = align_of::<Self>();
        Layout::from_size_align(size, align).unwrap()
    }

    /// layout for indirect table
    fn table_layout(len: u32) -> Layout {
        Layout::from_size_align(
            size_of::<VMFuncRef>() * len as usize,
            align_of::<VMFuncRef>(),
        )
        .unwrap()
    }

    pub fn get_memory(&self) -> Option<VMMemoryInstance> {
        if let Some(mem) = &self.offsets().memory {
            // memory_base is alaways at offset 0
            // but mem.page_num is depend on the size of usize
            debug_assert_eq!(mem.memory_base, 0);
            let base_ptr: *const *const u8 = unsafe { self.vmctx_plus_offset(0) };
            let base = unsafe { base_ptr.read() };
            let raw = match mem.vis {
                VMMemoryVisibility::Private => {
                    let page_num: *const u32 = unsafe { self.vmctx_plus_offset(mem.page_num) };
                    VMRawMemoryInstance::Defined(VMDefinedMemoryInstance {
                        base,
                        page_num: page_num.cast_mut(),
                    })
                }
                VMMemoryVisibility::Import => {
                    let page_num: *const *mut u32 = unsafe { self.vmctx_plus_offset(mem.page_num) };
                    VMRawMemoryInstance::Defined(VMDefinedMemoryInstance {
                        base,
                        page_num: unsafe { page_num.read() },
                    })
                }
                VMMemoryVisibility::Shared => {
                    let page_num: *const *const AtomicU32 =
                        unsafe { self.vmctx_plus_offset(mem.page_num) };
                    let page_num = unsafe { page_num.read() };
                    let page_num = unsafe { Arc::from_raw(page_num) };
                    VMRawMemoryInstance::Shared(VMSharedMemoryInstance { base, page_num })
                }
            };
            Some(VMMemoryInstance {
                raw,
                initial: mem.initial,
                maximum: mem.maximum,
            })
        } else {
            None
        }
    }

    pub unsafe fn get_global(&mut self, global: &VMStoredGlobal, import: bool) -> VMGlobalInstance {
        let ptr = if global.indirect {
            let ptr: *const *mut u8 = self.vmctx_plus_offset(global.offset);
            ptr.read()
        } else {
            let ptr: *mut u8 = self.vmctx_plus_offset_mut(global.offset);
            ptr
        };
        VMGlobalInstance {
            ptr,
            ty: GlobalType::new(
                global.ty,
                module::Mutability::from(!import || global.indirect),
            ),
        }
    }

    pub unsafe fn get_table(&mut self, table: &VMTable) -> VMTableInstance {
        let raw = if table.indirect {
            let ptr_ptr: *const *mut VMFuncRef = self.vmctx_plus_offset_mut(table.index);
            let len_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.len_ptr);
            let ptr = ptr_ptr.read();
            let len = len_ptr.read();
            VMRawTableInstance::FuncRefIndirect(VMIndirectTableInstance { ptr, len })
        } else {
            let ptr: *mut VMFuncRef = self.vmctx_plus_offset_mut(table.index);
            VMRawTableInstance::FuncRefDirect(VMDirectTableInstance {
                ptr,
                len: table.initial,
            })
        };
        VMTableInstance {
            raw,
            initial: table.initial,
            maximum: table.maximum,
        }
    }

    pub fn get_func(&self, index: u32) -> NonNull<c_void> {
        let import_func_count = self.offsets().import_funcs.len();
        if index < import_func_count as u32 {
            let direct_addr = self.offsets().import_funcs[index as usize].addr;
            match direct_addr {
                Some(addr) => addr,
                None => {
                    let offset = self.offsets().import_funcs[index as usize].offset;
                    unsafe {
                        let ptr: *const NonNull<c_void> = self.vmctx_plus_offset(offset);
                        ptr.read()
                    }
                }
            }
        } else {
            let defined_index = index as usize - import_func_count;
            self.module.metadata().funcs[defined_index].addr.unwrap()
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
    unsafe fn init_import_memory(&mut self, ty: &VMMemory, memory: &VMRawMemoryInstance) {
        match ty.vis {
            VMMemoryVisibility::Private => unreachable!(),
            VMMemoryVisibility::Import => {
                if let VMRawMemoryInstance::Defined(mem) = memory {
                    let base_ptr: *mut *const u8 =
                        unsafe { self.vmctx_plus_offset_mut(ty.memory_base) };
                    let page_num: *mut *mut u32 =
                        unsafe { self.vmctx_plus_offset_mut(ty.page_num) };
                    base_ptr.write(mem.base);
                    page_num.write(mem.page_num)
                } else {
                    unreachable!()
                }
            }
            VMMemoryVisibility::Shared => {
                if let VMRawMemoryInstance::Shared(mem) = memory {
                    let base_ptr: *mut *const u8 =
                        unsafe { self.vmctx_plus_offset_mut(ty.memory_base) };
                    let page_num: *mut *const AtomicU32 =
                        unsafe { self.vmctx_plus_offset_mut(ty.page_num) };
                    base_ptr.write(mem.base);
                    let page_num_ptr = Arc::into_raw(mem.page_num.clone());
                    page_num.write(page_num_ptr)
                } else {
                    unreachable!()
                }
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
    unsafe fn init_import_global(&mut self, ty: &VMStoredGlobal, global: &VMGlobalInstance) {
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
    unsafe fn init_import_table(&mut self, ty: &VMTable, table: &VMIndirectTableInstance) {
        debug_assert!(ty.indirect);
        let ptr_ptr: *mut *mut VMFuncRef = self.vmctx_plus_offset_mut(ty.index);
        let len_ptr: *mut *mut u32 = self.vmctx_plus_offset_mut(ty.len_ptr);
        ptr_ptr.write(table.ptr);
        len_ptr.write(table.len);
    }

    /// initialize import function:
    ///
    /// import indirect functions: module.offsets().import_funcs.addr == None
    /// this function don't check type or abi.
    unsafe fn init_import_func(&mut self, ty: &ImportFunc, func: NonNull<c_void>) {
        debug_assert!(ty.addr.is_none());
        let addr: *mut *const c_void = self.vmctx_plus_offset_mut(ty.offset);
        addr.write(func.as_ptr())
    }

    /// this function don't set import item, those should be initilized by
    /// init_import_* before call this function.
    unsafe fn init_vmctx(&mut self) -> Result<()> {
        let module = self.module.clone();
        // init defined memory
        if let Some(mem) = &module.offsets().memory {
            if mem.vis == VMMemoryVisibility::Private {
                let initial = mem.initial;
                let base = module.engine().setup_memory(initial)?;
                let base_ptr: *mut *mut u8 = unsafe { self.vmctx_plus_offset_mut(mem.memory_base) };
                let page_num: *mut u32 = unsafe { self.vmctx_plus_offset_mut(mem.page_num) };
                base_ptr.write(base);
                page_num.write(initial);
            }
        }
        // init defined global
        for global in module
            .offsets()
            .globals
            .iter()
            .skip(module.offsets().import_global_count as usize)
        {
            match global {
                VMGlobal::Mut(global) => self.init_global(global),
                VMGlobal::Const(_) => {}
            }
        }
        for table in module
            .offsets()
            .tables
            .iter()
            .skip(module.offsets().import_table_count as usize)
        {
            if table.indirect {
                let layout = Self::table_layout(table.initial);
                let ptr = alloc_zeroed(layout).cast::<VMFuncRef>();
                let ptr_ptr: *mut *mut VMFuncRef = self.vmctx_plus_offset_mut(table.index);
                let len_ptr: *mut *mut u32 = self.vmctx_plus_offset_mut(table.len_ptr);
                ptr_ptr.write(ptr);
                let len: &mut u32 = Box::leak(Box::new(table.initial));
                len_ptr.write(len);
            }
        }
        // init active element segments
        for (elem_index, elem) in module.metadata().elems.iter().enumerate() {
            match &elem.kind {
                ElementKind::Active { index, offset } => {
                    let offset = match offset {
                        Offset::Const(o) => *o,
                        Offset::Global(idx) => {
                            let global_ty = &module.offsets().globals[*idx as usize];
                            match global_ty {
                                VMGlobal::Mut(global_ty) => {
                                    debug_assert!(global_ty.indirect);
                                    let ptr: *const *const u32 =
                                        self.vmctx_plus_offset(global_ty.offset);
                                    ptr.read().read()
                                }
                                _ => return Error::invalid_const_expr(),
                            }
                        }
                    };
                    self.init_table(
                        elem_index as u32,
                        *index,
                        elem.items.len() as u32,
                        0,
                        offset,
                    )?;
                }
                _ => {}
            }
        }
        // 3.5 init active data segments
        for (data_index, data) in module.metadata().datas.iter().enumerate() {
            match &data.kind {
                DataKind::Active { offset } => {
                    let offset = match offset {
                        Offset::Const(o) => *o,
                        Offset::Global(idx) => {
                            let global_ty = &module.offsets().globals[*idx as usize];
                            match global_ty {
                                VMGlobal::Mut(global_ty) => {
                                    debug_assert!(global_ty.indirect);
                                    let ptr: *const *const u32 =
                                        self.vmctx_plus_offset(global_ty.offset);
                                    ptr.read().read()
                                }
                                _ => return Error::invalid_const_expr(),
                            }
                        }
                    };
                    self.init_memory(data_index as u32, data.data.len() as u32, 0, offset)?;
                }
                _ => {}
            }
        }
        // 3.6 run start function
        if let Some(start) = module.metadata().start_func {
            let import_func_len = module.offsets().import_funcs.len();
            let addr = module.metadata().funcs[start as usize - import_func_len]
                .addr
                .unwrap();
            let func: extern "C-unwind" fn(*mut VMContext) = unsafe { core::mem::transmute(addr) };
            crate::catch_unwind(|| func(self.vmctx()))?;
        }
        Ok(())
    }

    unsafe fn init_memory(
        &mut self,
        data_index: u32,
        len: u32,
        src_offset: u32,
        dst_offset: u32,
    ) -> Result<()> {
        let module = self.module.clone();
        let mut memory = self.get_memory().unwrap();
        let data = &module.metadata().datas[data_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        let src = &data.data[src_offset..src_offset + len];
        memory.write(dst_offset, src)?;
        Ok(())
    }

    unsafe fn init_global(&mut self, global: &VMStoredGlobal) {
        if global.indirect {
            let addr = global.init.into_raw_boxed();
            self.vmctx_plus_offset_mut::<*mut u8>(global.offset)
                .write(addr)
        } else {
            VMGlobalInstance::write_raw(self.vmctx_plus_offset_mut(global.offset), global.init);
        }
    }

    unsafe fn init_table(
        &mut self,
        elem_index: u32,
        table: u32,
        len: u32,
        src_offset: u32,
        dst_offset: u32,
    ) -> Result<()> {
        let module = self.module.clone();
        let table = &module.offsets().tables[table as usize];
        let elem = &module.metadata().elems[elem_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        let src = &elem.items[src_offset..src_offset + len];
        let mut table_inst = self.get_table(table);
        let dst = &mut table_inst.raw.get_mut()[dst_offset..dst_offset + len];
        let import_func_len = module.offsets().import_funcs.len();
        for idx in 0..len {
            let funcidx = src[idx] as usize;
            if funcidx < import_func_len {
                let func = &module.offsets().import_funcs[funcidx];
                dst[idx].type_index = func.type_index;
                dst[idx].vmctx = self.vmctx();
                dst[idx].native_call = match func.addr {
                    Some(ptr) => ptr,
                    None => self
                        .vmctx_plus_offset::<NonNull<c_void>>(func.offset)
                        .read(),
                };
            } else {
                let func = &module.metadata().funcs[funcidx - import_func_len];
                dst[idx].type_index = func.type_index;
                dst[idx].vmctx = self.vmctx();
                dst[idx].native_call = match func.addr {
                    Some(ptr) => ptr,
                    None => {
                        return Err(Box::new(Error::SymbolMissing {
                            symbol: format!("func{funcidx}"),
                            msg: "can't resolve defined function",
                        }));
                    }
                }
            }
        }
        Ok(())
    }

    pub unsafe fn table_grow(&mut self, table: u32, size: u32) -> Result<u32> {
        let table = self.offsets().tables[table as usize].clone();
        let ptr_ptr: *const *mut VMFuncRef = self.vmctx_plus_offset_mut(table.index);
        let len_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.len_ptr);
        let ptr = ptr_ptr.read();
        let len_ptr = len_ptr.read();
        let len = len_ptr.read();
        let new_size = len as usize + size as usize;
        let maximum = table
            .maximum
            .unwrap_or_else(|| self.engine().table_size_limit());
        if new_size > maximum.get() as usize {
            return Error::table_overflow();
        }
        let layout = Self::table_layout(len);
        let new_ptr = realloc(ptr.cast(), layout, new_size);
        if new_ptr.is_null() {
            return Error::table_overflow();
        } else {
            len_ptr.write(new_size as u32);
            Ok(len)
        }
    }
}

#[repr(C, align(16))]
pub(crate) struct VMContext {
    _maker: core::marker::PhantomPinned,
}

/// Global, point to anywhere
///
/// For direct global, the lifetime is associated to instance's vmctx.
/// For indirect global, the lifetime is associated to the Store it belong to.
#[derive(Debug)]
pub(crate) struct VMGlobalInstance {
    pub ptr: *mut u8,
    pub ty: GlobalType,
}

impl VMGlobalInstance {
    pub fn new(ty: GlobalType, val: Val) -> Result<VMGlobalInstance> {
        ensure!(val.ty() == ty.content(), TypeMismatchSnafu);
        let ptr = unsafe { val.into_raw_boxed() };
        Ok(Self { ptr, ty })
    }

    /// drop a VMGlobalInstance created from
    /// VMGlobalInstance::new/Val::into_boxed.
    pub unsafe fn drop_manually(self) {
        // see Val::into_boxed
        match self.ty.content() {
            ValType::I32 => drop(Box::from_raw(self.ptr as *mut i32)),
            ValType::I64 => drop(Box::from_raw(self.ptr as *mut i64)),
            ValType::F32 => drop(Box::from_raw(self.ptr as *mut f32)),
            ValType::F64 => drop(Box::from_raw(self.ptr as *mut f64)),
            ValType::V128 => todo!("v128"),
            ValType::Ref(_) => todo!("ref"),
        }
    }

    pub fn get(&self) -> Val {
        unsafe {
            match self.ty.content() {
                ValType::I32 => Val::I32(self.ptr.cast::<i32>().read()),
                ValType::I64 => Val::I64(self.ptr.cast::<i64>().read()),
                ValType::F32 => Val::F32(self.ptr.cast::<f32>().read()),
                ValType::F64 => Val::F64(self.ptr.cast::<f64>().read()),
                ValType::V128 => todo!("v128"),
                ValType::Ref(_) => todo!("ref"),
            }
        }
    }

    pub fn set(&mut self, val: Val) -> Result<()> {
        ensure!(val.ty() == self.ty.content(), TypeMismatchSnafu);
        ensure!(self.ty.mutability() == Mutability::Var, TypeMismatchSnafu);
        unsafe { Self::write_raw(self.ptr, val) }
        Ok(())
    }

    unsafe fn write_raw(ptr: *mut u8, val: Val) {
        match val.ty() {
            ValType::I32 => ptr.cast::<i32>().write(val.get_i32_unchecked()),
            ValType::I64 => ptr.cast::<i64>().write(val.get_i64_unchecked()),
            ValType::F32 => ptr.cast::<f32>().write(val.get_f32_unchecked()),
            ValType::F64 => ptr.cast::<f64>().write(val.get_f64_unchecked()),
            ValType::V128 => todo!("v128"),
            ValType::Ref(_) => todo!("ref"),
        }
    }
}

pub(crate) struct VMMemoryInstance {
    /// base pointer and current size of this memory, in wasm pages.
    pub raw: VMRawMemoryInstance,

    /// Initial size of this memory, in wasm pages.
    pub initial: u32,

    /// Optional maximum size of this memory, in wasm pages.
    pub maximum: Option<NonZeroU32>,
}

impl VMMemoryInstance {
    pub fn new(engine: &Engine, ty: MemoryType) -> Result<Self> {
        let initial = ty.initial;
        let maximum: Option<NonZeroU32> = ty.maximum;
        let base = engine.setup_memory(initial)?;
        let raw = if ty.shared {
            VMRawMemoryInstance::Shared(VMSharedMemoryInstance {
                base,
                page_num: Arc::new(AtomicU32::new(initial)),
            })
        } else {
            VMRawMemoryInstance::Defined(VMDefinedMemoryInstance {
                base,
                page_num: Box::leak(Box::new(initial)),
            })
        };
        Ok(Self {
            raw,
            initial,
            maximum,
        })
    }

    pub fn ty(&self) -> MemoryType {
        MemoryType {
            shared: matches!(self.raw, VMRawMemoryInstance::Shared(_)),
            initial: self.initial,
            maximum: self.maximum,
        }
    }

    pub fn read(&self, offset: usize, buffer: &mut [u8]) -> Result<()> {
        let ok = buffer
            .len()
            .checked_add(offset)
            .map(|offset| offset <= self.data_size())
            .unwrap_or(false);
        ensure!(ok, MemoryOutofBoundSnafu);
        let src = unsafe { core::slice::from_raw_parts(self.data_ptr().add(offset), buffer.len()) };
        buffer.copy_from_slice(src);
        Ok(())
    }

    pub fn write(&mut self, offset: usize, buffer: &[u8]) -> Result<()> {
        let ok = buffer
            .len()
            .checked_add(offset)
            .map(|offset| offset <= self.data_size())
            .unwrap_or(false);
        ensure!(ok, MemoryOutofBoundSnafu);
        let dst =
            unsafe { core::slice::from_raw_parts_mut(self.data_ptr().add(offset), buffer.len()) };
        dst.copy_from_slice(buffer);
        Ok(())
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
            VMRawMemoryInstance::Defined(d) => unsafe { d.page_num.read() },
            VMRawMemoryInstance::Shared(s) => s.page_num.load(Ordering::Acquire),
        }
    }

    pub(crate) unsafe fn set_page_num(&self, size: u32) {
        match &self.raw {
            VMRawMemoryInstance::Defined(d) => unsafe { d.page_num.write(size) },
            VMRawMemoryInstance::Shared(s) => s.page_num.store(size, Ordering::Release),
        }
    }

    pub unsafe fn drop_manually(self, engine: &Engine) {
        engine.drop_memory(&self)
    }

    pub unsafe fn get<T>(&self, ptr: MemPtr<T>) -> *mut T {
        let ptr = ptr.0 as usize;
        if ptr >= self.data_size() {
            panic!(
                "memory out of bound, pagesize: 0x{:0x?}, address: 0x{:0x?}",
                self.size(),
                ptr
            )
        }
        self.data_ptr().add(ptr) as _
    }

    pub unsafe fn set<T>(&self, ptr: MemPtr<T>, val: T) {
        let ptr = ptr.0 as usize;
        if ptr >= self.data_size() {
            panic!(
                "memory out of bound, pagesize: 0x{:0x?}, address: 0x{:0x?}",
                self.size(),
                ptr
            )
        }
        self.data_ptr().add(ptr).cast::<T>().write(val)
    }
}

/// A pointer to Memory Instance
pub(crate) enum VMRawMemoryInstance {
    /// Memory Instance for both defined and import memory
    ///
    /// For defined memory, the lifetime is associated to instance's vmctx.
    /// For import memory, the lifetime is associated to the Store it belong to.
    Defined(VMDefinedMemoryInstance),
    /// Memory Instance for shared memory
    ///
    /// the lifetime is managed using atomic reference count on page_num
    Shared(VMSharedMemoryInstance),
}

/// Memory Instance for both defined and import memory
///
/// For defined memory, the lifetime is associated to instance's vmctx.
/// For import memory, the lifetime is associated to the Store it belong to.
#[derive(Debug)]
pub(crate) struct VMDefinedMemoryInstance {
    /// the base address of this memory
    ///
    /// it's a constant for each memory instance,
    /// even after calling memory.grow
    pub base: *const u8,

    /// the pointer to the number of pages in this memory
    pub page_num: *mut u32,
}

/// Memory Instance for shared memory
///
/// the lifetime is managed using atomic reference count on page_num
#[derive(Clone, Debug)]
pub(crate) struct VMSharedMemoryInstance {
    /// the base address of this memory
    ///
    /// it's a constant for each memory instance,
    /// even after calling memory.grow
    pub base: *const u8,

    /// the arc pointer to the number of pages in this memory
    pub page_num: Arc<AtomicU32>,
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

// TODO: add another field to this. make sure size is 4*usize, align is usize
#[derive(Debug)]
#[repr(C)]
pub(crate) struct VMFuncRef {
    // ABI: pointer
    /// Pointer to function
    pub native_call: NonNull<c_void>,
    // ABI: pointer
    /// Pointer to VMContext
    pub vmctx: *mut VMContext,
    // ABI: u32
    /// type index for this function.
    pub type_index: u32,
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

impl VMTableInstance {
    pub fn new(engine: &Engine, ty: TableType, init: Val) -> Result<Self> {
        todo!("fill init");
        todo!()
    }

    pub fn ty(&self) -> TableType {
        TableType {
            element_type: RefType::FUNCREF,
            initial: self.initial,
            maximum: self.maximum,
        }
    }

    pub fn get(&self, index: u32) -> Option<Val> {
        todo!()
    }

    pub fn set(&mut self, index: u32, val: Val) -> Result<()> {
        todo!()
    }

    pub fn size(&self) -> u32 {
        todo!()
    }

    pub fn grow(&mut self, delta: u32, init: Val) -> Result<u32> {
        todo!()
    }

    pub fn copy(
        dst: &mut Self,
        dst_index: u32,
        src: &Self,
        src_index: u32,
        len: u32,
    ) -> Result<()> {
        todo!()
    }

    pub fn fill(&mut self, dst: u32, val: Val, len: u32) -> Result<()> {
        todo!()
    }
}

#[derive(Debug)]
pub enum VMRawTableInstance {
    /// Table Instance for defined non growable table
    ///
    /// the lifetime is associated to instance's vmctx
    FuncRefDirect(VMDirectTableInstance),
    /// Table Instance for import or growable table
    ///
    /// the lifetime is associated to the Store it belong to.
    FuncRefIndirect(VMIndirectTableInstance),
}

impl VMRawTableInstance {
    pub fn get(&self) -> &[VMFuncRef] {
        let (ptr, len) = match &self {
            Self::FuncRefDirect(d) => (d.ptr, d.len),
            Self::FuncRefIndirect(i) => (i.ptr, unsafe { i.len.read() }),
        };
        unsafe { core::slice::from_raw_parts(ptr, len as usize) }
    }

    pub fn get_mut(&mut self) -> &mut [VMFuncRef] {
        let (ptr, len) = match &self {
            Self::FuncRefDirect(d) => (d.ptr, d.len),
            Self::FuncRefIndirect(i) => (i.ptr, unsafe { i.len.read() }),
        };
        unsafe { core::slice::from_raw_parts_mut(ptr, len as usize) }
    }
}

/// Table Instance for defined non growable table
///
/// the lifetime is associated to instance's vmctx
#[derive(Debug)]
pub(crate) struct VMDirectTableInstance {
    pub ptr: *mut VMFuncRef,
    pub len: u32,
}

#[derive(Debug)]
/// Table Instance for import or growable table
///
/// the lifetime is associated to the Store it belong to.
pub(crate) struct VMIndirectTableInstance {
    pub ptr: *mut VMFuncRef,
    pub len: *mut u32,
}
