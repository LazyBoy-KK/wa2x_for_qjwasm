use std::{
    alloc::{self, handle_alloc_error, Layout},
    ffi::c_void,
    marker::PhantomData,
    mem::{align_of, size_of},
    ptr::NonNull,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
};

use super::send_sync_ptr::SendSyncPtr;
use color_eyre::{
    eyre::{bail, ensure},
    Result,
};

use crate::{
    engine::PAGE_SIZE,
    module::{
        DataKind, ElementKind, ImportFunc, Module, Offset, VMGlobal, VMMemory, VMMemoryVisibility,
        VMOffsets, VMStoredGlobal, VMTable, Val,
    },
    *,
};

// repr(C) here to ensure vmctx is last field
#[repr(C)]
pub struct InstanceInner {
    module: Module,
    pub(crate) wasi: Box<crate::wasi::WasiState>,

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
        let layout = Self::alloc_layout(module.offsets());
        unsafe {
            let ptr = alloc::alloc_zeroed(layout);
            if ptr.is_null() {
                handle_alloc_error(layout)
            }
            Self::new_in(module, ptr)
        }
    }

    /// start wasi preview1 command module
    pub fn start(&mut self) -> Result<()> {
        let start = self
            .module
            .metadata()
            .exports
            .get("_start")
            .expect("_start not found");
        ensure!(start.ty == ExternalKind::Func, "_start is not function");
        let index = start.index;
        let import_func_len = self.module.offsets().import_funcs.len();
        let addr = self.module.metadata().funcs[index as usize - import_func_len]
            .addr
            .unwrap();
        let func: extern "C-unwind" fn(*mut VMContext) = unsafe { core::mem::transmute(addr) };
        std::panic::catch_unwind(|| func(self.vmctx())).map_err(|e| {
            if let Ok(s) = e.downcast::<String>() {
                color_eyre::eyre::Report::msg(*s)
            } else {
                color_eyre::eyre::Report::msg("run _start failed")
            }
        })?;
        Ok(())
    }

    /// create instance in given address
    ///
    /// # Unsafety
    /// this pointer must be valid and have the same layout from Self::alloc_layout
    pub unsafe fn new_in(module: Module, ptr: *mut u8) -> Result<NonNull<InstanceInner>> {
        let vmctx_ptr = ptr.add(size_of::<InstanceInner>()).cast::<VMContext>();
        let ptr = ptr.cast::<InstanceInner>();
        ptr.write(InstanceInner {
            // FIXME: remove this clone
            module,
            wasi: Box::new(crate::wasi::WasiState::new()),
            vmctx_self_reference: SendSyncPtr::new(NonNull::new(vmctx_ptr).unwrap()),
            vmctx: VMContext {
                _maker: core::marker::PhantomPinned,
            },
        });
        let inst = &mut *ptr;
        inst.init_vmctx()?; // FIXME: dealloc memory if failed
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
        let addr = std::ptr::addr_of!(self.vmctx);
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

    fn alloc_layout(offsets: &VMOffsets) -> Layout {
        let size = size_of::<InstanceInner>()
            .checked_add(offsets.size.get())
            .unwrap();
        let align = align_of::<Self>();
        alloc::Layout::from_size_align(size, align).unwrap()
    }

    /// layout for indirect table
    fn table_layout(len: u32) -> (Layout, Layout) {
        let types_layout =
            Layout::from_size_align(size_of::<u32>() * len as usize, align_of::<u32>()).unwrap();
        let ptrs_layout =
            Layout::from_size_align(size_of::<usize>() * len as usize, align_of::<usize>())
                .unwrap();
        (types_layout, ptrs_layout)
    }

    pub(crate) fn get_memory(&self) -> Option<VMMemoryInstance> {
        if let Some(mem) = &self.offsets().memory {
            // memory_base is alaways at offset 0
            // but mem.page_num is depend on the size of usize
            debug_assert_eq!(mem.memory_base, 0);
            let base_ptr: *const *const u8 = unsafe { self.vmctx_plus_offset(0) };
            let base = unsafe { base_ptr.read() };
            match mem.vis {
                VMMemoryVisibility::Defined => {
                    let page_num: *const u32 = unsafe { self.vmctx_plus_offset(mem.page_num) };
                    Some(VMMemoryInstance::Defined(VMDefinedMemoryInstance {
                        base,
                        page_num: page_num.cast_mut(),
                    }))
                }
                VMMemoryVisibility::Import => {
                    let page_num: *const *mut u32 = unsafe { self.vmctx_plus_offset(mem.page_num) };
                    Some(VMMemoryInstance::Defined(VMDefinedMemoryInstance {
                        base,
                        page_num: unsafe { page_num.read() },
                    }))
                }
                VMMemoryVisibility::Shared => {
                    let page_num: *const *const AtomicU32 =
                        unsafe { self.vmctx_plus_offset(mem.page_num) };
                    let page_num = unsafe { page_num.read() };
                    let page_num = unsafe { Arc::from_raw(page_num) };
                    Some(VMMemoryInstance::Shared(VMSharedMemoryInstance {
                        base,
                        page_num,
                    }))
                }
            }
        } else {
            None
        }
    }

    pub(crate) unsafe fn get_global(
        &mut self,
        global: &VMStoredGlobal,
        import: bool,
    ) -> VMGlobalInstance {
        let ptr = if global.indirect {
            let ptr: *const *mut u8 = self.vmctx_plus_offset(global.offset);
            ptr.read()
        } else {
            let ptr: *mut u8 = self.vmctx_plus_offset_mut(global.offset);
            ptr
        };
        VMGlobalInstance {
            ptr,
            ty: GlobalType {
                content_type: global.ty,
                mutable: !import || global.indirect,
            },
        }
    }

    pub(crate) unsafe fn get_table(&mut self, table: &VMTable) -> VMTableInstance {
        if table.indirect {
            let types_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.types);
            let ptrs_ptr: *const *mut usize = self.vmctx_plus_offset_mut(table.ptrs);
            let len_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.len_pos);
            let types = types_ptr.read();
            let ptrs = ptrs_ptr.read();
            let len = len_ptr.read();
            VMTableInstance::Indirect(VMIndirectTableInstance { types, ptrs, len })
        } else {
            let types: *mut u32 = self.vmctx_plus_offset_mut(table.types);
            let ptrs: *mut usize = self.vmctx_plus_offset_mut(table.ptrs);
            VMTableInstance::Direct(VMDirectTableInstance {
                types,
                ptrs,
                len: table.initial,
            })
        }
    }

    pub(crate) fn get_func(&self, index: u32) -> NonNull<c_void> {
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
    /// shared memory: mem.vis == VMMemoryVisibility::Shared (shared memory must import to work)
    ///
    /// possible source:
    /// 1. exported and defined in vmctx. note that most module export its memory.
    /// 2. external managed. e.g. shared memory.
    unsafe fn init_import_memory(&mut self, ty: &VMMemory, memory: &VMMemoryInstance) {
        match ty.vis {
            VMMemoryVisibility::Defined => unreachable!(),
            VMMemoryVisibility::Import => {
                if let VMMemoryInstance::Defined(mem) = memory {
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
                if let VMMemoryInstance::Shared(mem) = memory {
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
            let val = global.read();
            // set import to false to allow write
            let mut target_global = self.get_global(&ty, false);
            target_global.write(val).unwrap()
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
        let types_ptr: *mut *mut u32 = self.vmctx_plus_offset_mut(ty.types);
        let ptrs_ptr: *mut *mut usize = self.vmctx_plus_offset_mut(ty.ptrs);
        let len_ptr: *mut *mut u32 = self.vmctx_plus_offset_mut(ty.len_pos);
        types_ptr.write(table.types);
        ptrs_ptr.write(table.ptrs);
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

    /// this function don't set import item, those should be initilized by init_import_* before call this function.
    unsafe fn init_vmctx(&mut self) -> Result<()> {
        let module = self.module.clone();
        // init defined memory
        if let Some(mem) = &module.offsets().memory {
            if mem.vis == VMMemoryVisibility::Defined {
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
                VMGlobal::Stored(global) => self.init_global(global),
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
                let (types_layout, ptrs_layout) = Self::table_layout(table.initial);
                let types = alloc::alloc_zeroed(types_layout).cast::<u32>();
                let ptrs = alloc::alloc_zeroed(ptrs_layout).cast::<usize>();
                let types_ptr: *mut *mut u32 = self.vmctx_plus_offset_mut(table.types);
                let ptrs_ptr: *mut *mut usize = self.vmctx_plus_offset_mut(table.ptrs);
                let len_ptr: *mut *mut u32 = self.vmctx_plus_offset_mut(table.len_pos);
                types_ptr.write(types);
                ptrs_ptr.write(ptrs);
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
                                VMGlobal::Stored(global_ty) => {
                                    debug_assert!(global_ty.indirect);
                                    let ptr: *const *const u32 =
                                        self.vmctx_plus_offset(global_ty.offset);
                                    ptr.read().read()
                                }
                                _ => bail!("invalid const expression"),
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
                                VMGlobal::Stored(global_ty) => {
                                    debug_assert!(global_ty.indirect);
                                    let ptr: *const *const u32 =
                                        self.vmctx_plus_offset(global_ty.offset);
                                    ptr.read().read()
                                }
                                _ => bail!("invalid const expression"),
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
            std::panic::catch_unwind(|| func(self.vmctx())).map_err(|e| {
                if let Ok(s) = e.downcast::<String>() {
                    color_eyre::eyre::Report::msg(*s)
                } else {
                    color_eyre::eyre::Report::msg("run start failed")
                }
            })?;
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
        let memory = self.get_memory().unwrap();
        let base = memory.base();
        let size = memory.page_num() as usize * PAGE_SIZE;
        let data = &module.metadata().datas[data_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        let memory = core::slice::from_raw_parts_mut(base, size);
        let src = &data.data[src_offset..src_offset + len];
        let dst = &mut memory[dst_offset..dst_offset + len];
        dst.copy_from_slice(src);
        Ok(())
    }

    unsafe fn init_global(&mut self, global: &VMStoredGlobal) {
        if global.indirect {
            let addr = match global.ty {
                ValType::I32 => {
                    Box::leak(Box::new(global.init.get_i32_unchecked())) as *mut _ as *mut u8
                }
                ValType::I64 => {
                    Box::leak(Box::new(global.init.get_i64_unchecked())) as *mut _ as *mut u8
                }
                ValType::F32 => {
                    Box::leak(Box::new(global.init.get_f32_unchecked())) as *mut _ as *mut u8
                }
                ValType::F64 => {
                    Box::leak(Box::new(global.init.get_f64_unchecked())) as *mut _ as *mut u8
                }
                _ => todo!("v128 or ref"),
            };
            self.vmctx_plus_offset_mut::<*mut u8>(global.offset)
                .write(addr)
        } else {
            match global.ty {
                ValType::I32 => self
                    .vmctx_plus_offset_mut::<i32>(global.offset)
                    .write(global.init.get_i32_unchecked()),
                ValType::I64 => self
                    .vmctx_plus_offset_mut::<i64>(global.offset)
                    .write(global.init.get_i64_unchecked()),
                ValType::F32 => self
                    .vmctx_plus_offset_mut::<f32>(global.offset)
                    .write(global.init.get_f32_unchecked()),
                ValType::F64 => self
                    .vmctx_plus_offset_mut::<f64>(global.offset)
                    .write(global.init.get_f64_unchecked()),
                _ => todo!("v128 or ref"),
            }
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
        let table_inst = self.get_table(table);
        let dst_types = &mut table_inst.types()[dst_offset..dst_offset + len];
        let dst_ptrs = &mut table_inst.ptrs()[dst_offset..dst_offset + len];
        let import_func_len = module.offsets().import_funcs.len();
        for idx in 0..len {
            let funcidx = src[idx] as usize;
            if funcidx < import_func_len {
                let func = &module.offsets().import_funcs[funcidx];
                dst_types[idx] = func.type_index;
                dst_ptrs[idx] = match func.addr {
                    Some(ptr) => ptr.as_ptr() as usize,
                    None => self.vmctx_plus_offset::<usize>(func.offset).read(),
                }
            } else {
                let func = &module.metadata().funcs[funcidx - import_func_len];
                dst_types[idx] = func.type_index;
                dst_ptrs[idx] = match func.addr {
                    Some(ptr) => ptr.as_ptr() as usize,
                    None => bail!("Can't resolve defined func{funcidx}"),
                }
            }
        }
        Ok(())
    }

    pub(crate) unsafe fn table_grow(&mut self, table: u32, size: u32) -> Result<u32> {
        let table = self.offsets().tables[table as usize].clone();
        let types_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.types);
        let ptrs_ptr: *const *mut usize = self.vmctx_plus_offset_mut(table.ptrs);
        let len_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.len_pos);
        let types = types_ptr.read();
        let ptrs = ptrs_ptr.read();
        let len_ptr = len_ptr.read();
        let len = len_ptr.read();
        let new_size = len as usize + size as usize;
        let maximum = table
            .maximum
            .unwrap_or_else(|| self.engine().table_size_limit());
        if new_size > maximum as usize {
            bail!("Failed to grow table: reach maximum")
        }
        let (types_layout, ptrs_layout) = Self::table_layout(len);
        let new_types_ptr = alloc::realloc(types.cast(), types_layout, new_size);
        let new_ptrs_ptr = alloc::realloc(ptrs.cast(), ptrs_layout, new_size);
        if new_ptrs_ptr.is_null() || new_types_ptr.is_null() {
            bail!("Failed to grow table");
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
/// For defined global, the lifetime is associated to instance's vmctx.
/// For import global, the lifetime is associated to the Store it belong to.
#[derive(Debug)]
pub(crate) struct VMGlobalInstance {
    pub ptr: *mut u8,
    pub ty: GlobalType,
}

impl VMGlobalInstance {
    pub unsafe fn read(&self) -> Val {
        match self.ty.content_type {
            ValType::I32 => Val::I32(self.ptr.cast::<i32>().read()),
            ValType::I64 => Val::I64(self.ptr.cast::<i64>().read()),
            ValType::F32 => Val::F32(self.ptr.cast::<f32>().read()),
            ValType::F64 => Val::F64(self.ptr.cast::<f64>().read()),
            ValType::V128 => todo!("v128"),
            ValType::Ref(_) => todo!("ref"),
        }
    }
    pub unsafe fn write(&mut self, val: Val) -> Result<()> {
        ensure!(val.ty() == self.ty.content_type, "type mismatch");
        ensure!(self.ty.mutable, "try to write inmutable global");
        match self.ty.content_type {
            ValType::I32 => self.ptr.cast::<i32>().write(val.get_i32_unchecked()),
            ValType::I64 => self.ptr.cast::<i64>().write(val.get_i64_unchecked()),
            ValType::F32 => self.ptr.cast::<f32>().write(val.get_f32_unchecked()),
            ValType::F64 => self.ptr.cast::<f64>().write(val.get_f64_unchecked()),
            ValType::V128 => todo!("v128"),
            ValType::Ref(_) => todo!("ref"),
        }
        Ok(())
    }
}

/// A pointer to Memory Instance
pub(crate) enum VMMemoryInstance {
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

impl VMMemoryInstance {
    pub fn base(&self) -> *mut u8 {
        match self {
            Self::Defined(d) => d.base.cast_mut(),
            Self::Shared(s) => s.base.cast_mut(),
        }
    }
    pub fn page_num(&self) -> u32 {
        match self {
            Self::Defined(d) => unsafe { d.page_num.read() },
            Self::Shared(s) => s.page_num.load(Ordering::Acquire),
        }
    }
    pub fn set_page_num(&self, val: u32) {
        match self {
            Self::Defined(d) => unsafe { d.page_num.write(val) },
            Self::Shared(s) => s.page_num.store(val, Ordering::Release),
        }
    }
    pub unsafe fn get<T>(&self, ptr: MemPtr<T>) -> *mut T {
        let ptr = ptr.0 as usize;
        let page_num = self.page_num() as usize;
        if ptr >= page_num * PAGE_SIZE {
            panic!(
                "memory out of bound, pagesize: 0x{:0x?}, address: 0x{:0x?}",
                page_num, ptr
            )
        }
        self.base().add(ptr) as _
    }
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
#[derive(Debug)]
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

#[derive(Debug)]
pub(crate) enum VMTableInstance {
    /// Table Instance for defined non growable table
    ///
    /// the lifetime is associated to instance's vmctx
    Direct(VMDirectTableInstance),
    /// Table Instance for import or growable table
    ///
    /// the lifetime is associated to the Store it belong to.
    Indirect(VMIndirectTableInstance),
}

impl VMTableInstance {
    pub fn types(&self) -> &mut [u32] {
        let (types, len) = match self {
            Self::Direct(d) => (d.types, d.len),
            Self::Indirect(i) => (i.types, unsafe { i.len.read() }),
        };
        unsafe { core::slice::from_raw_parts_mut(types, len as usize) }
    }

    pub fn ptrs(&self) -> &mut [usize] {
        let (ptrs, len) = match self {
            Self::Direct(d) => (d.ptrs, d.len),
            Self::Indirect(i) => (i.ptrs, unsafe { i.len.read() }),
        };
        unsafe { core::slice::from_raw_parts_mut(ptrs, len as usize) }
    }
}

/// Table Instance for defined non growable table
///
/// the lifetime is associated to instance's vmctx
#[derive(Debug)]
pub(crate) struct VMDirectTableInstance {
    pub types: *mut u32,
    pub ptrs: *mut usize,
    pub len: u32,
}

#[derive(Debug)]
/// Table Instance for import or growable table
///
/// the lifetime is associated to the Store it belong to.
pub(crate) struct VMIndirectTableInstance {
    pub types: *mut u32,
    pub ptrs: *mut usize,
    pub len: *mut u32,
}
