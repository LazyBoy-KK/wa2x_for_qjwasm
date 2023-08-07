//! 本模块提供一个简化版本的Instance
//!
//! # 缺失的功能
//!
//! 1. 本模块不支持导入如下类型
//!
//! * 全局对象Global
//! * 表Table
//! * 内存Memory
//! * 未在aot compiler中定义为direct import的函数Func
//!
//! 2. 本模块不需要指定导入项
//! 3. 本模块不支持调用未知签名的函数
//!

use std::{
    alloc::{self, handle_alloc_error, Layout},
    mem::{align_of, size_of},
    ptr::NonNull,
    sync::{atomic::AtomicUsize, Arc},
};

use color_eyre::{
    eyre::{bail, ensure},
    Result,
};

use wasmparser::{ExternalKind, GlobalType, ValType};

use crate::{
    memory::PAGE_SIZE,
    module::{
        DataKind, ElementKind, Module, Offset, VMGlobal, VMOffsets, VMStoredGlobal, VMTable, Val,
    },
    send_sync_ptr::SendSyncPtr,
    MemPtr,
};

/// Simple Instance don't import any memory/global/table
pub struct Instance {
    pub(crate) inner: NonNull<InstanceInner>,
}

impl Instance {
    pub fn exports(&self) -> () {}

    pub fn get_export(&self, name: &str) -> () {}

    pub fn get_typed_func(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_memory(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_global(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_table(&self, name: &str) -> Option<()> {
        None
    }
}

// repr(C) here to ensure vmctx is last field
#[repr(C)]
pub(crate) struct InstanceInner {
    module: Module,
    pub(crate) wasi: Box<crate::WasiState>,
    count: AtomicUsize,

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
        ensure!(
            module
                .inner
                .metadata
                .imports
                .iter()
                .all(|i| i.ty == wasmparser::ExternalKind::Func),
            "simple instance only support import function"
        );
        let layout = Self::alloc_layout(module.offsets());
        unsafe {
            let ptr = alloc::alloc_zeroed(layout);
            if ptr.is_null() {
                handle_alloc_error(layout)
            }
            Self::new_in(module, ptr)
        }
    }

    pub fn start(&mut self, module: Module) -> Result<()> {
        let start = module
            .inner
            .metadata
            .exports
            .get("_start")
            .expect("_start not found");
        ensure!(start.ty == ExternalKind::Func, "_start is not function");
        let index = start.index;
        let import_func_len = module.offsets().import_funcs.len();
        let addr = module.inner.metadata.funcs[index as usize - import_func_len]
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
    /// the layout of this pointer must same as the value from Self::alloc_layout
    pub unsafe fn new_in(module: Module, ptr: *mut u8) -> Result<NonNull<InstanceInner>> {
        let vmctx_ptr = ptr.add(size_of::<InstanceInner>()).cast::<VMContext>();
        let ptr = ptr.cast::<InstanceInner>();
        ptr.write(InstanceInner {
            // FIXME: remove this clone
            module: module.clone(),
            wasi: Box::new(crate::WasiState::new()),
            count: AtomicUsize::new(1),
            vmctx_self_reference: SendSyncPtr::new(NonNull::new(vmctx_ptr).unwrap()),
            vmctx: VMContext {
                _maker: core::marker::PhantomPinned,
            },
        });
        let inst = &mut *ptr;
        inst.init_vmctx(module)?;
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

    pub(crate) fn get_memory(&self) -> Option<&VMMemoryInstance> {
        if let Some(mem) = &self.offsets().memory {
            Some(unsafe { &*self.vmctx_plus_offset(mem.memory_base) })
        } else {
            None
        }
    }

    unsafe fn get_memory_mut(&mut self, offset: u32) -> &mut VMMemoryInstance {
        unsafe { &mut *self.vmctx_plus_offset_mut(offset) }
    }

    unsafe fn init_vmctx(&mut self, module: Module) -> Result<()> {
        // init memory
        if let Some(mem) = &module.offsets().memory {
            let offset = mem.memory_base;
            let initial = mem.initial;
            let base = module.engine().setup_memory(initial)?;
            let mem_inst = self.get_memory_mut(offset);
            mem_inst.base = base;
            mem_inst.page_num = initial;
        }
        // alloc indirect global
        // TODO:
        // init global
        for global in &module.offsets().globals {
            match global {
                VMGlobal::Stored(global) => self.init_global(global),
                VMGlobal::Const(_) => {}
            }
        }
        // resolve import functions
        // TODO: skip this in simple instance
        // alloc indirect tables
        // TODO: skip this in simple instance
        // init active element segments
        for (elem_index, elem) in module.inner.metadata.elems.iter().enumerate() {
            match &elem.kind {
                ElementKind::Active { index, offset } => {
                    let offset = match offset {
                        Offset::Const(o) => *o,
                        Offset::Global(_) => todo!("import global"),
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
        for (data_index, data) in module.inner.metadata.datas.iter().enumerate() {
            match &data.kind {
                DataKind::Active { offset } => {
                    let offset = match offset {
                        Offset::Const(o) => *o,
                        Offset::Global(_) => todo!("import global"),
                    };
                    self.init_memory(
                        module.clone(),
                        data_index as u32,
                        data.data.len() as u32,
                        0,
                        offset,
                    )?;
                }
                _ => {}
            }
        }
        // 3.6 run start function
        if let Some(start) = module.inner.metadata.start_func {
            let import_func_len = module.offsets().import_funcs.len();
            let addr = module.inner.metadata.funcs[start as usize - import_func_len]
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

    unsafe fn init_global(&mut self, global: &VMStoredGlobal) {
        if global.indirect {
            todo!()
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
                _ => todo!(),
            }
        }
    }

    unsafe fn get_table_mut(&mut self, table: &VMTable) -> VMTableInstance {
        if table.indirect {
            let types_ptr: *const *mut u32 = self.vmctx_plus_offset_mut(table.types);
            let ptrs_ptr: *const *mut usize = self.vmctx_plus_offset_mut(table.ptrs);
            let len_ptr: *const u32 = self.vmctx_plus_offset_mut(table.len);
            let types_ptr = types_ptr.read();
            let ptrs_ptr = ptrs_ptr.read();
            let len = len_ptr.read() as usize;
            VMTableInstance {
                types: core::slice::from_raw_parts_mut(types_ptr, len),
                ptrs: core::slice::from_raw_parts_mut(ptrs_ptr, len),
            };
            todo!();
        } else {
            let types_ptr: *mut u32 = self.vmctx_plus_offset_mut(table.types);
            let ptrs_ptr: *mut usize = self.vmctx_plus_offset_mut(table.ptrs);
            VMTableInstance {
                types: core::slice::from_raw_parts_mut(types_ptr, table.initial as usize),
                ptrs: core::slice::from_raw_parts_mut(ptrs_ptr, table.initial as usize),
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
        let elem = &module.inner.metadata.elems[elem_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        let src = &elem.items[src_offset..src_offset + len];
        let table_inst = self.get_table_mut(table);
        let dst_types = &mut table_inst.types[dst_offset..dst_offset + len];
        let dst_ptrs = &mut table_inst.ptrs[dst_offset..dst_offset + len];
        let import_func_len = module.offsets().import_funcs.len();
        for idx in 0..len {
            let funcidx = src[idx] as usize;
            if funcidx < import_func_len {
                let func = &module.offsets().import_funcs[funcidx];
                dst_types[idx] = func.type_index;
                dst_ptrs[idx] = match func.addr {
                    Some(ptr) => ptr.as_ptr() as usize,
                    None => {
                        let ptr = self.vmctx_plus_offset::<usize>(func.offset).read();
                        todo!("indirect import function")
                    }
                }
            } else {
                let func = &module.inner.metadata.funcs[funcidx - import_func_len];
                dst_types[idx] = func.type_index;
                dst_ptrs[idx] = match func.addr {
                    Some(ptr) => ptr.as_ptr() as usize,
                    None => bail!("Can't resolve defined func{funcidx}"),
                }
            }
        }
        Ok(())
    }

    unsafe fn init_memory(
        &mut self,
        module: Module,
        data_index: u32,
        len: u32,
        src_offset: u32,
        dst_offset: u32,
    ) -> Result<()> {
        let memory = self.get_memory().unwrap();
        let base = memory.base;
        let size = memory.page_num as usize * PAGE_SIZE;
        let data = &module.inner.metadata.datas[data_index as usize];
        let len = len as usize;
        let src_offset = src_offset as usize;
        let dst_offset = dst_offset as usize;
        let memory = core::slice::from_raw_parts_mut(base, size);
        let src = &data.data[src_offset..src_offset + len];
        let dst = &mut memory[dst_offset..dst_offset + len];
        dst.copy_from_slice(src);
        Ok(())
    }
}

#[repr(C, align(16))]
pub(crate) struct VMContext {
    _maker: core::marker::PhantomPinned,
}

// keep the layout of this struct same in runtime/module and aot/finish_store_setup
#[derive(Debug)]
#[repr(C)]
pub(crate) struct VMMemoryInstance {
    /// the base address of this memory
    pub base: *mut u8,
    /// the number of pages in this memory
    pub page_num: u32,
}

impl VMMemoryInstance {
    pub unsafe fn get_mut(&self) -> &'static mut [u8] {
        core::slice::from_raw_parts_mut(self.base, self.page_num as usize * PAGE_SIZE)
    }
    pub unsafe fn get<T>(&self, ptr: MemPtr<T>) -> *mut T {
        let ptr = ptr.0 as usize;
        if ptr >= self.page_num as usize * PAGE_SIZE {
            panic!("memory out of bound, pagesize: 0x{:0x?}, address: 0x{:0x?}", self.page_num, ptr)
        }
        self.base.add(ptr).cast()
    }
}

#[derive(Debug)]
pub(crate) struct VMTableInstance<'ctx> {
    pub types: &'ctx mut [u32],
    pub ptrs: &'ctx mut [usize],
}
