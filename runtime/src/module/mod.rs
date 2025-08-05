// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{boxed::Box, sync::Arc, vec::Vec};
use core::{
    any::Any,
    ffi::c_void,
    fmt::Debug,
    mem::{align_of, size_of},
    num::NonZeroU32,
    panic::RefUnwindSafe,
    ptr::NonNull,
};

use hashbrown::HashMap;

#[cfg(feature = "jit")]
mod jit;
#[cfg(feature = "elf_loader")]
pub(crate) mod loader;
mod metadata;
mod parse;

use crate::*;

#[derive(Clone)]
pub struct Module {
    inner: Arc<ModuleInner>,
}

impl Module {
    pub fn imports<'module>(
        &'module self,
    ) -> impl ExactSizeIterator<Item = ImportType<'module>> + 'module {
        self.inner.metadata.imports.iter().map(|i| ImportType {
            module: i.module,
            name: i.name,
            index: i.index,
            ty: self.map_item_to_type(i.ty, i.index as usize),
        })
    }

    pub fn exports<'module>(
        &'module self,
    ) -> impl ExactSizeIterator<Item = ExportType<'module>> + 'module {
        self.inner.metadata.exports.iter().map(|ext| ExportType {
            name: ext.name,
            index: ext.index,
            ty: self.map_item_to_type(ext.ty, ext.index as usize),
        })
    }

    pub fn get_export(&self, name: &str) -> Option<ExternType> {
        let idx = self.inner.metadata.export2idx.get(name)?;
        let ext = &self.inner.metadata.exports[*idx as usize];
        Some(self.map_item_to_type(ext.ty, ext.index as usize))
    }

    fn map_item_to_type(&self, ty: ExternalKind, index: usize) -> ExternType {
        match ty {
            ExternalKind::Func => {
                let import_func_count = self.inner.metadata.offsets.import_funcs.len();
                let type_index = if index < import_func_count {
                    self.inner.metadata.offsets.import_funcs[index].type_index
                } else {
                    self.inner.metadata.funcs[index - import_func_count].type_index
                };
                ExternType::Func(self.inner.metadata.func_types[type_index as usize].clone())
            }
            ExternalKind::Global => {
                let global = &self.inner.metadata.offsets.globals[index];
                ExternType::Global(GlobalType::new(global.ty(), global.mutablity().into()))
            }
            ExternalKind::Memory => {
                let memory = self.inner.metadata.offsets.memory.as_ref().unwrap();
                ExternType::Memory(MemoryType {
                    shared: memory.vis == VMMemoryVisibility::Shared,
                    initial: memory.initial,
                    maximum: memory.maximum,
                })
            }
            ExternalKind::Table => {
                let table = &self.inner.metadata.offsets.tables[index];
                ExternType::Table(TableType {
                    element_type: RefType::FUNCREF,
                    initial: table.initial,
                    maximum: table.maximum,
                })
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub fn engine(&self) -> Engine {
        self.inner.engine.clone()
    }

    pub fn custom_section<'module>(
        &'module self,
        name: &'module str,
    ) -> impl Iterator<Item = &'module [u8]> + 'module {
        self.inner
            .metadata
            .customs
            .iter()
            .filter(move |sec| sec.name == name)
            .map(|sec| sec.data)
    }

    #[inline]
    pub fn metadata(&self) -> &Metadata {
        &self.inner.metadata
    }

    #[inline]
    pub fn offsets(&self) -> &VMOffsets {
        &self.metadata().offsets
    }

    pub(crate) fn type_check(&self, ty: &FuncType, index: u32) -> Result<()> {
        let res = self
            .metadata()
            .func_types
            .get(index as usize)
            .map(|t| t == ty);
        if res != Some(true) {
            Err(Box::new(Error::IncompatibleImport))
        } else {
            Ok(())
        }
    }
}

#[cfg(all(unix, feature = "libloading"))]
pub(crate) type AOTLibrary = libloading::os::unix::Library;
#[cfg(all(windows, feature = "libloading"))]
pub(crate) type AOTLibrary = libloading::os::windows::Library;

pub enum Library {
    #[cfg(feature = "libloading")]
    AOTLibrary(AOTLibrary),
    #[cfg(feature = "jit")]
    JITLibrary(jit::JITLibrary),
    #[cfg(feature = "elf_loader")]
    ELFLibrary(loader::ELFLibrary),
}

pub(crate) struct ModuleInner {
    engine: Engine,
    metadata: Metadata,
    #[allow(unused)]
    library: Library,
}

#[derive(Debug, Default)]
pub struct Metadata {
    pub offsets: VMOffsets,
    pub func_types: Vec<FuncType>,
    pub trampoline: Trampoline,
    pub imports: Vec<ImportItem>,
    pub funcs: Vec<InternalFunc>,
    pub export2idx: HashMap<&'static str, u32>,
    pub exports: Vec<ExportItem>,
    pub init: Option<NonNull<c_void>>,
    pub start_func: Option<u32>,
    pub elems: Vec<ElementItem>,
    pub datas: Vec<DataItem>,
    pub customs: Vec<CustomSection>,
}

/// This struct computes offsets to fields within `VMContext` and other
/// related structs that JIT code accesses directly.
#[derive(Debug, Clone, Default)]
pub struct VMOffsets {
    pub size: VMOffset,
    pub memory: Option<VMMemory>,
    pub globals: Vec<VMGlobal>,
    pub import_funcs: Vec<ImportFunc>,
    pub tables: Vec<VMTable>,
    pub import_global_count: u32,
    pub import_table_count: u32,
    pub drop_maps: u32,
}

#[derive(Debug, Clone, Default)]
#[repr(transparent)]
pub struct VMOffset(u32);

impl VMOffset {
    pub fn new() -> VMOffset {
        VMOffset(0)
    }

    #[inline]
    fn add_offset(&mut self, width: u32, align: u32) -> u32 {
        debug_assert!(align.is_power_of_two());
        let val = (self.0 + (align - 1)) / align * align;
        self.0 = val + width;
        val
    }

    #[inline]
    fn add_size<T>(&mut self) -> u32 {
        self.add_array::<T>(1)
    }

    #[inline]
    fn add_array<T>(&mut self, len: u32) -> u32 {
        let align = align_of::<T>() as u32;
        let width = size_of::<T>() as u32 * len;
        self.add_offset(width, align)
    }

    pub fn get(&self) -> usize {
        self.0 as usize
    }
}

impl VMOffsets {
    // keep sync with finish_vmctx_setup
    pub(crate) fn fill_offset(&mut self, dropmaps: u32) {
        let mut size = VMOffset::new();
        if let Some(mem) = &mut self.memory {
            mem.memory_base = size.add_size::<usize>();
            mem.page_num = if mem.vis == VMMemoryVisibility::Private {
                size.add_size::<u32>()
            } else {
                size.add_size::<usize>()
            };
            mem.maximum_offset = if mem.vis == VMMemoryVisibility::Private {
                size.add_size::<u32>()
            } else {
                u32::MAX
            };
        }
        for g in &mut self.globals {
            match g {
                VMGlobal::Mut(global) => {
                    if global.indirect {
                        global.offset = size.add_size::<usize>();
                    } else {
                        global.offset = size.add_offset(global.size(), global.align());
                    }
                }
                VMGlobal::Const(_) => {}
            }
        }
        for impfunc in &mut self.import_funcs {
            impfunc.offset = match impfunc.linkage {
                ImportFuncLinkage::Address => size.add_size::<usize>(),
                ImportFuncLinkage::FuncRef => size.add_size::<VMFuncRef>(),
            };
        }
        for table in &mut self.tables {
            if table.indirect {
                table.index = size.add_size::<usize>();
                table.len_ptr = size.add_size::<usize>();
            } else {
                table.index = if table.ty == RefType::FUNCREF {
                    size.add_array::<VMFuncRef>(table.initial)
                } else {
                    size.add_array::<usize>(table.initial)
                };
                table.len_ptr = 0;
            }
        }
        let dropmaps_size = dropmaps.div_ceil(8);
        self.drop_maps = size.add_array::<u8>(dropmaps_size);
        #[cfg(feature = "softmmu")]
        if let Some(mem) = &mut self.memory {
            use crate::engine::SOFTMMU_SIZE;
            #[cfg(feature = "softmmu_32bit_pte")]
            {
                mem.softmmu = size.add_array::<u16>(SOFTMMU_SIZE as u32);
            }
            #[cfg(feature = "softmmu_64bit_pte")]
            {
                mem.softmmu = size.add_array::<u64>(SOFTMMU_SIZE as u32);
            }
        }
        self.size = size;
    }
}

#[derive(Debug, Clone, Default)]
pub struct Trampoline {
    /// unsafe extern "C-unwind" fn(*const VMFuncRef, *mut ValRaw)
    pub a2w: Vec<Option<NonNull<c_void>>>,
    /// unsafe extern "C-unwind" fn(*const VMArrayCallContext, ... )
    pub w2a: Vec<Option<NonNull<c_void>>>,
}

pub struct ImportType<'module> {
    module: &'module str,
    name: &'module str,
    index: u32,
    ty: ExternType,
}

impl<'module> ImportType<'module> {
    pub fn module(&self) -> &str {
        self.module
    }

    pub fn name(&self) -> &str {
        self.name
    }

    pub fn ty(&self) -> ExternType {
        self.ty.clone()
    }

    pub fn index(&self) -> u32 {
        self.index
    }
}

pub struct ExportType<'module> {
    name: &'module str,
    index: u32,
    ty: ExternType,
}

impl<'module> ExportType<'module> {
    pub fn name(&self) -> &str {
        self.name
    }

    pub fn ty(&self) -> ExternType {
        self.ty.clone()
    }

    pub fn index(&self) -> u32 {
        self.index
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExternType {
    Func(FuncType),
    Global(GlobalType),
    Table(TableType),
    Memory(MemoryType),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Mutability {
    Const,
    Var,
}

impl From<bool> for Mutability {
    fn from(value: bool) -> Self {
        if value {
            Mutability::Var
        } else {
            Mutability::Const
        }
    }
}

impl From<Mutability> for bool {
    fn from(mutability: Mutability) -> Self {
        mutability == Mutability::Var
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct GlobalType(wasmparser::GlobalType);

impl GlobalType {
    pub fn new(content: ValType, mutability: Mutability) -> Self {
        Self(wasmparser::GlobalType {
            content_type: content,
            mutable: mutability.into(),
            shared: false,
        })
    }

    pub fn content(&self) -> ValType {
        self.0.content_type
    }

    pub fn mutability(&self) -> Mutability {
        self.0.mutable.into()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TableType {
    /// The table's element type.
    pub element_type: RefType,
    /// Initial size of this table, in elements.
    pub initial: u32,
    /// Optional maximum size of the table, in elements.
    pub maximum: Option<NonZeroU32>,
}

impl TableType {
    pub fn new(ty: RefType, initial: u32, maximum: Option<u32>) -> TableType {
        Self {
            element_type: ty,
            initial,
            maximum: maximum.map(|v| NonZeroU32::new(v).unwrap()),
        }
    }

    pub fn element(&self) -> RefType {
        self.element_type
    }

    pub fn minimum(&self) -> u32 {
        self.initial
    }

    pub fn maximum(&self) -> Option<u32> {
        self.maximum.map(|v| v.get())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct MemoryType {
    /// Whether or not this is a "shared" memory, indicating that it should be
    /// send-able across threads and the `maximum` field is always present for
    /// valid types.
    ///
    /// This is part of the threads proposal in WebAssembly.
    pub shared: bool,

    /// Initial size of this memory, in wasm pages.
    pub initial: u32,

    /// Optional maximum size of this memory, in wasm pages.
    pub maximum: Option<NonZeroU32>,
}

impl MemoryType {
    pub fn new(initial: u32, maximum: Option<u32>) -> MemoryType {
        Self {
            shared: false,
            initial,
            maximum: maximum.map(|v| NonZeroU32::new(v).unwrap()),
        }
    }

    pub fn shared(initial: u32, maximum: u32) -> MemoryType {
        Self {
            shared: true,
            initial,
            maximum: Some(NonZeroU32::new(maximum).unwrap()),
        }
    }

    pub fn is_shared(&self) -> bool {
        self.shared
    }

    pub fn minimum(&self) -> u32 {
        self.initial
    }

    pub fn maximum(&self) -> Option<u32> {
        self.maximum.map(|v| v.get())
    }
}

#[derive(Debug, Clone)]
pub struct ImportItem {
    /// The module being imported from.
    pub module: &'static str,
    /// The name of the imported item.
    pub name: &'static str,
    /// The index of this imported item in VMOffsets
    pub index: u32,
    /// The type of this imported item.
    pub ty: ExternalKind,
}

#[derive(Debug)]
pub struct ExportItem {
    /// The name of the exported item.
    pub name: &'static str,
    /// The index of this exported item in VMOffsets
    pub index: u32,
    /// The type of this exported item.
    pub ty: ExternalKind,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum VMMemoryVisibility {
    /// memory is not shared (in threads proposal) and not import. (Every memory should export)
    Private,
    /// memory is import, but is not shared (in threads proposal)
    Import,
    /// memory is both import, export and shared (in threads proposal)
    Shared,
}

#[derive(Debug, Clone)]
pub struct VMMemory {
    /// offset of memory_base in vmctx.
    /// type: usize
    pub memory_base: u32,
    /// offset of page_num in vmctx.
    /// type: u32 for wasm32.
    pub page_num: u32,
    /// offset of maximum in vmctx.
    /// type: u32 for wasm32.
    /// only for private memory.
    pub maximum_offset: u32,
    /// offset of softmmu in vmctx.
    /// type: array of u16 or u64.
    #[cfg(feature = "softmmu")]
    pub softmmu: u32,
    /// how to access page_num
    /// Private: page_num is u32
    /// Import: page_num is &mut u32
    /// Shared: page_num is &AtomicU32
    pub vis: VMMemoryVisibility,
    /// Initial size of this memory, in wasm pages.
    pub initial: u32,
    /// Optional maximum size of this memory, in wasm pages.
    pub maximum: Option<NonZeroU32>,
}

#[derive(Debug, Clone)]
pub enum VMGlobal {
    Mut(VMStoredGlobal),
    Const(VMConstGlobal),
}

impl VMGlobal {
    pub fn ty(&self) -> ValType {
        match self {
            VMGlobal::Mut(s) => s.ty,
            VMGlobal::Const(c) => c.val.ty(),
        }
    }

    pub fn mutablity(&self) -> bool {
        if let VMGlobal::Mut(g) = self {
            g.mutable
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub struct VMStoredGlobal {
    pub offset: u32,
    pub ty: ValType,
    pub mutable: bool,
    pub indirect: bool,
}

impl VMStoredGlobal {
    fn size(&self) -> u32 {
        match self.ty {
            ValType::I32 | ValType::F32 => size_of::<u32>() as u32,
            ValType::I64 | ValType::F64 => size_of::<u64>() as u32,
            ValType::V128 => size_of::<V128>() as u32,
            ValType::Ref(_) => size_of::<usize>() as u32,
        }
    }

    fn align(&self) -> u32 {
        match self.ty {
            ValType::I32 | ValType::F32 => align_of::<u32>() as u32,
            ValType::I64 | ValType::F64 => align_of::<u64>() as u32,
            ValType::V128 => align_of::<V128>() as u32,
            ValType::Ref(_) => align_of::<usize>() as u32,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VMConstGlobal {
    pub val: Val,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union ValRaw {
    pub i32: i32,
    pub i64: i64,
    pub f32: f32,
    pub f64: f64,
    pub v128half: u64,
    pub funcref: Option<NonNull<VMFuncRef>>,
    pub externref: VMExternRef,
}

impl PartialEq for ValRaw {
    fn eq(&self, other: &Self) -> bool {
        unsafe { self.i64 == other.i64 }
    }
}

impl Debug for ValRaw {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        unsafe { write!(f, "{:0x?}", self.i64) }
    }
}

macro_rules! val_raw_enum_impl {
    ($({$var: ident, $ty: ty, $get_unchecked: ident}),*) => {$(
        #[inline]
        pub fn $get_unchecked(&self) -> $ty {
            unsafe { self.$var }
        }

        #[inline]
        pub fn $var(x: $ty) -> ValRaw {
            Self { $var: x }
        }
    )*};
}

impl ValRaw {
    val_raw_enum_impl! {
        {i32, i32, get_i32_unchecked},
        {i64, i64, get_i64_unchecked},
        {f32, f32, get_f32_unchecked},
        {f64, f64, get_f64_unchecked},
        {funcref, Option<NonNull<VMFuncRef>>, get_funcref_unchecked},
        {externref, VMExternRef, get_externref_unchecked}
    }

    pub unsafe fn get_val(&self, ty: ValType) -> Val {
        match ty {
            ValType::I32 => Val::I32(self.i32),
            ValType::I64 => Val::I64(self.i64),
            ValType::F32 => Val::F32(self.f32),
            ValType::F64 => Val::F64(self.f64),
            ValType::Ref(r) => {
                if r.is_extern_ref() {
                    Val::ExternRef(self.externref.into())
                } else {
                    Val::FuncRef(self.funcref)
                }
            }
            ValType::V128 => unreachable!(),
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Val {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    V128(V128),
    FuncRef(Option<NonNull<VMFuncRef>>),
	#[cfg(not(feature = "quickjs-wasm"))]
    ExternRef(Option<ExternRef>),
	#[cfg(feature = "quickjs-wasm")]
	ExternRef(Option<CustomExternRef>),
}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
#[repr(C)]
pub struct V128([u64; 2]);

impl V128 {
    pub fn low(&self) -> u64 {
        self.0[0]
    }

    pub fn high(&self) -> u64 {
        self.0[1]
    }

    pub fn new(low: u64, high: u64) -> Self {
        Self([low, high])
    }

    pub fn from_le_bytes(bytes: [u8; 16]) -> Self {
        let low = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
        let high = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        Self([low, high])
    }

    pub fn u128(&self) -> u128 {
        (self.low() as u128) | ((self.high() as u128) << 64)
    }
}

macro_rules! val_enum_impl {
    ($val: ident, $({$var: ident, $ty: ty, $get: ident, $unwrap: ident, $unchecked: ident}),*) => {$(
        #[inline]
        pub fn $get(&self) -> Option<$ty> {
            match self {
                Val::$var(val) => Some(val.clone()),
                _ => None
            }
        }

        #[inline]
        pub fn $unwrap(&self) -> $ty {
            self.$get().expect(concat!("expected ", stringify!($ty)))
        }

        #[inline]
        pub unsafe fn $unchecked(&self) -> $ty {
            self.$get().unwrap_unchecked()
        }
    )*};
}

impl Val {
	#[cfg(not(feature = "quickjs-wasm"))]
    val_enum_impl! {
        val,
        {I32, i32, i32, unwrap_i32, get_i32_unchecked},
        {I64, i64, i64, unwrap_i64, get_i64_unchecked},
        {F32, f32, f32, unwrap_f32, get_f32_unchecked},
        {F64, f64, f64, unwrap_f64, get_f64_unchecked},
        {V128, V128, v128, unwrap_v128, get_v128_unchecked},
        {FuncRef, Option<NonNull<VMFuncRef>>, funcref, unwrap_func, get_func_unchecked},
        {ExternRef, Option<ExternRef>, externref, unwrap_externref, get_externref_unchecked}
    }

	#[cfg(feature = "quickjs-wasm")]
    val_enum_impl! {
        val,
        {I32, i32, i32, unwrap_i32, get_i32_unchecked},
        {I64, i64, i64, unwrap_i64, get_i64_unchecked},
        {F32, f32, f32, unwrap_f32, get_f32_unchecked},
        {F64, f64, f64, unwrap_f64, get_f64_unchecked},
        {V128, V128, v128, unwrap_v128, get_v128_unchecked},
        {FuncRef, Option<NonNull<VMFuncRef>>, funcref, unwrap_func, get_func_unchecked},
        {ExternRef, Option<CustomExternRef>, externref, unwrap_externref, get_externref_unchecked}
    }

    pub fn zero(ty: ValType) -> Val {
        match ty {
            ValType::I32 => Val::I32(0),
            ValType::I64 => Val::I64(0),
            ValType::F32 => Val::F32(0.),
            ValType::F64 => Val::F64(0.),
            ValType::V128 => Val::V128(V128([0, 0])),
            ValType::Ref(r) => Val::null(r),
        }
    }

    pub fn null(r: RefType) -> Val {
        if r.is_extern_ref() {
            Val::ExternRef(None)
        } else {
            Val::FuncRef(None)
        }
    }

    pub fn ty(&self) -> ValType {
        match self {
            Val::I32(_) => ValType::I32,
            Val::I64(_) => ValType::I64,
            Val::F32(_) => ValType::F32,
            Val::F64(_) => ValType::F64,
            Val::V128(_) => ValType::V128,
            Val::FuncRef(_) => ValType::Ref(RefType::FUNCREF),
            Val::ExternRef(_) => ValType::Ref(RefType::EXTERNREF),
        }
    }

    pub fn into_raw(self) -> ValRaw {
        match self {
            Val::I32(v) => ValRaw::i32(v),
            Val::I64(v) => ValRaw::i64(v),
            Val::F32(v) => ValRaw::f32(v),
            Val::F64(v) => ValRaw::f64(v),
            Val::V128(v) => unreachable!(),
            Val::ExternRef(r) => ValRaw::externref(r.into()),
            Val::FuncRef(r) => ValRaw::funcref(r),
        }
    }

    pub fn v128_into_raw(self) -> [ValRaw; 2] {
        match self {
            Val::V128(v) => {
                let high = ValRaw { v128half: v.high() };
                let low = ValRaw { v128half: v.low() };
                [low, high]
            }
            _ => unreachable!(),
        }
    }

    pub fn into_raw_boxed(self) -> *mut u8 {
        match self {
            Val::I32(v) => Box::leak(Box::new(v)) as *mut _ as *mut u8,
            Val::I64(v) => Box::leak(Box::new(v)) as *mut _ as *mut u8,
            Val::F32(v) => Box::leak(Box::new(v)) as *mut _ as *mut u8,
            Val::F64(v) => Box::leak(Box::new(v)) as *mut _ as *mut u8,
            Val::V128(v) => Box::leak(Box::new(v)) as *mut _ as *mut u8,
            Val::ExternRef(r) => Box::leak(Box::new(VMExternRef::from(r))) as *mut _ as *mut u8,
            Val::FuncRef(r) => Box::leak(Box::new(r)) as *mut _ as *mut u8,
        }
    }

    pub fn into_ref(self) -> Option<Ref> {
        match self {
            Val::ExternRef(r) => Some(Ref::ExternRef(r.into())),
            Val::FuncRef(r) => Some(Ref::FuncRef(r)),
            _ => None,
        }
    }
}

pub(crate) trait ValRawSize {
    fn size(&self) -> usize;
}

impl ValRawSize for ValType {
    fn size(&self) -> usize {
        match self {
            ValType::V128 => 2,
            _ => 1,
        }
    }
}

impl ValRawSize for Val {
    fn size(&self) -> usize {
        match self {
            Val::V128(_) => 2,
            _ => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportFunc {
    pub type_index: u32,
    pub offset: u32,
    pub linkage: ImportFuncLinkage,
    #[cfg(feature = "plt_import")]
    pub addr: Option<NonNull<c_void>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFuncLinkage {
    #[cfg(feature = "plt_import")]
    GOT,
    Address,
    FuncRef,
}

impl ImportFuncLinkage {
    // FIXME: load from build.rs
    fn from_module_name(module: &str) -> Self {
        let is_wasi = module == "wasi_snapshot_preview1";
        if is_wasi {
            Self::Address
        } else {
            Self::FuncRef
        }
    }
}

#[derive(Debug)]
pub struct InternalFunc {
    pub type_index: u32,
    pub addr: NonNull<c_void>,
}

#[derive(Debug, Clone)]
pub struct VMTable {
    /// offset of item array in vmctx
    /// type: [len x item] when !indirect
    /// type: ptr when indirect
    pub index: u32,
    /// type: ptr when indirect
    pub len_ptr: u32,
    /// indirect: value is accessed via indirect pointer
    /// when initial != maximum or is import or export
    pub indirect: bool,
    /// initial length
    pub initial: u32,
    pub maximum: Option<NonZeroU32>,
    pub ty: RefType,
}

#[derive(Debug)]
pub struct ElementItem {
    pub ty: RefType,
    pub kind: ElementKind,
    /// index of function.
    /// u32::MAX is null
    pub items: Vec<u32>,
}

#[derive(Debug)]
pub enum ElementKind {
    Active,
    /// wasm 2.0 reference-types
    /// used by ref.func
    Declared,
    /// wasm 2.0 bulk-memory-operations
    /// used by table.init
    Passive,
}

#[derive(Debug)]
pub struct DataItem {
    pub kind: DataKind,
    pub data: &'static [u8],
}

#[derive(Debug)]
pub enum DataKind {
    Active,
    /// wasm 2.0 bulk-memory-operations
    /// used by memory.init
    Passive,
}

#[derive(Debug)]
pub struct CustomSection {
    pub name: &'static str,
    pub data: &'static [u8],
}
