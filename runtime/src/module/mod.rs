use std::{
    collections::HashMap, ffi::c_void, hint::unreachable_unchecked, mem::size_of, ptr::NonNull,
    sync::Arc,
};

#[cfg(feature = "jit")]
mod jit;
mod loader;
mod metadata;
mod parse;

#[cfg(feature = "jit")]
use wasm_llvm::inkwell::execution_engine::ExecutionEngine;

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
        self.inner.metadata.exports.values().map(|ext| ExportType {
            name: ext.name,
            index: ext.index,
            ty: self.map_item_to_type(ext.ty, ext.index as usize),
        })
    }

    pub fn get_export(&self, name: &str) -> Option<ExternType> {
        if let Some(ext) = self.inner.metadata.exports.get(name) {
            Some(self.map_item_to_type(ext.ty, ext.index as usize))
        } else {
            None
        }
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
                ExternType::Global(GlobalType {
                    content_type: global.ty(),
                    mutable: global.mutablity(),
                })
            }
            ExternalKind::Memory => {
                let memory = self.inner.metadata.offsets.memory.as_ref().unwrap();
                ExternType::Memory(MemoryType {
                    memory64: false,
                    shared: memory.vis == VMMemoryVisibility::Shared,
                    initial: memory.initial as u64,
                    maximum: memory.maximum.map(|m| m as u64),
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

    pub fn custom_section<'module>(&'module self, name: &str) -> Option<&'module [u8]> {
        for sec in &self.inner.metadata.customs {
            if sec.name == name {
                return Some(sec.data);
            }
        }
        None
    }

    #[inline]
    pub(crate) fn metadata(&self) -> &Metadata {
        &self.inner.metadata
    }

    #[inline]
    pub(crate) fn offsets(&self) -> &VMOffsets {
        &self.metadata().offsets
    }
}

#[cfg(unix)]
pub(crate) type AOTLibrary = libloading::os::unix::Library;
#[cfg(windows)]
pub(crate) type AOTLibrary = libloading::os::windows::Library;

#[cfg(feature = "jit")]
pub(crate) struct ExecutionEnginePtr(usize);

#[cfg(feature = "jit")]
impl ExecutionEnginePtr {
    pub fn new(engine: ExecutionEngine) -> Self {
        let box_engine = Box::new(engine);
        let ptr = Box::into_raw(box_engine) as usize;
        Self(ptr)
    }
}

#[cfg(feature = "jit")]
impl Drop for ExecutionEnginePtr {
    fn drop(&mut self) {
        unsafe {
            let _ = Box::from_raw(self.0 as *mut ExecutionEngine);
        }
    }
}

enum Library {
    AOTLibrary(AOTLibrary),
    // ExecutionEngine pointer
    #[cfg(feature = "jit")]
    ExecutionEngine(ExecutionEnginePtr),
}

pub(crate) struct ModuleInner {
    engine: Engine,
    metadata: Metadata,
    library: Library,
}

#[derive(Debug, Default)]
pub(crate) struct Metadata {
    pub offsets: VMOffsets,
    pub func_types: Vec<FuncType>,
    pub imports: Vec<ImportItem>,
    pub funcs: Vec<InternalFunc>,
    pub exports: HashMap<&'static str, ExportItem>,
    pub start_func: Option<u32>,
    pub elems: Vec<ElementItem>,
    pub datas: Vec<DataItem>,
    pub customs: Vec<CustomSection>,
}

/// This struct computes offsets to fields within `VMContext` and other
/// related structs that JIT code accesses directly.
#[derive(Debug, Clone, Default)]
pub(crate) struct VMOffsets {
    pub size: VMOffset,
    pub memory: Option<VMMemory>,
    pub globals: Vec<VMGlobal>,
    pub import_funcs: Vec<ImportFunc>,
    pub tables: Vec<VMTable>,
    pub import_global_count: u32,
    pub import_table_count: u32,
}

#[derive(Debug, Clone, Default)]
#[repr(transparent)]
pub(crate) struct VMOffset(u32);

impl VMOffset {
    pub fn new() -> VMOffset {
        VMOffset(0)
    }

    #[inline]
    fn add_offset(&mut self, width: u32) -> u32 {
        debug_assert!(width.is_power_of_two());
        let val = (self.0 + (width - 1)) / width * width;
        self.0 = val + width;
        val
    }

    #[inline]
    fn add_size<T>(&mut self) -> u32 {
        self.add_offset(size_of::<T>() as u32)
    }

    fn add_array(&mut self, len: u32, width: u32) -> u32 {
        debug_assert!(width.is_power_of_two());
        let val = (self.0 + (width - 1)) / width * width;
        self.0 = val + width * len;
        val
    }

    pub fn get(&self) -> usize {
        self.0 as usize
    }
}

impl VMOffsets {
    // keep sync with finish_store_setup
    pub(crate) fn fill_offset(&mut self) {
        let mut size = VMOffset::new();
        if let Some(mem) = &mut self.memory {
            // FIXME: SoftMMU have different layout
            mem.memory_base = size.add_size::<usize>();
            mem.page_num = if mem.vis == VMMemoryVisibility::Defined {
                size.add_size::<u32>()
            } else {
                size.add_size::<usize>()
            };
        }
        for g in &mut self.globals {
            match g {
                VMGlobal::Stored(stored) => {
                    if stored.indirect {
                        stored.offset = size.add_size::<usize>();
                    } else {
                        stored.offset = size.add_offset(stored.size());
                    }
                }
                VMGlobal::Const(_) => {}
            }
        }
        for impfunc in &mut self.import_funcs {
            if impfunc.addr.is_none() {
                impfunc.offset = size.add_size::<usize>();
            }
        }
        for table in &mut self.tables {
            if table.indirect {
                table.types = size.add_size::<usize>();
                table.ptrs = size.add_size::<usize>();
                table.len_pos = size.add_size::<usize>();
            } else {
                table.types = size.add_array(table.initial, size_of::<u32>() as u32);
                table.ptrs = size.add_array(table.initial, size_of::<usize>() as u32);
            }
        }
        self.size = size;
    }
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

#[derive(Debug, Clone)]
pub enum ExternType {
    Func(FuncType),
    Global(GlobalType),
    Table(TableType),
    Memory(MemoryType),
}

#[derive(Debug, Clone)]
pub(crate) struct ImportItem {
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
pub(crate) struct ExportItem {
    /// The name of the exported item.
    pub name: &'static str,
    /// The index of this exported item in VMOffsets
    pub index: u32,
    /// The type of this exported item.
    pub ty: ExternalKind,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum VMMemoryVisibility {
    /// memory is not shared (in threads proposal) and not import or export
    Defined,
    /// memory is import, but is not shared (in threads proposal)
    Import,
    /// memory is both import, export and shared (in threads proposal)
    Shared,
}

#[derive(Debug, Clone)]
pub(crate) struct VMMemory {
    /// offset of memory_base in store.
    /// type: usize
    pub memory_base: u32,
    /// offset of page_num in store.
    /// type: u32 for wasm32.
    pub page_num: u32,
    /// how to access page_num
    /// Private: page_num is u32
    /// Import: page_num is &mut u32
    /// Shared: page_num is &AtomicU32
    pub vis: VMMemoryVisibility,
    /// Initial size of this memory, in wasm pages.
    pub initial: u32,
    /// Optional maximum size of this memory, in wasm pages.
    pub maximum: Option<u32>,
}

#[derive(Debug, Clone)]
pub(crate) enum VMGlobal {
    Stored(VMStoredGlobal),
    Const(VMConstGlobal),
}

impl VMGlobal {
    fn ty(&self) -> ValType {
        match self {
            VMGlobal::Stored(s) => s.ty,
            VMGlobal::Const(c) => c.val.ty(),
        }
    }
    fn mutablity(&self) -> bool {
        matches!(self, VMGlobal::Stored(_))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct VMStoredGlobal {
    pub offset: u32,
    pub ty: ValType,
    pub indirect: bool,
    pub init: Val,
}

impl VMStoredGlobal {
    fn size(&self) -> u32 {
        match self.ty {
            ValType::I32 | ValType::F32 => size_of::<u32>() as u32,
            ValType::I64 | ValType::F64 => size_of::<u64>() as u32,
            ValType::V128 => size_of::<u128>() as u32,
            ValType::Ref(_) => size_of::<u64>() as u32,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct VMConstGlobal {
    pub val: Val,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Val {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
}

impl Val {
    pub fn zero(ty: ValType) -> Val {
        match ty {
            ValType::I32 => Val::I32(0),
            ValType::I64 => Val::I64(0),
            ValType::F32 => Val::F32(0.),
            ValType::F64 => Val::F64(0.),
            _ => todo!(),
        }
    }
    pub fn ty(&self) -> ValType {
        match self {
            Val::I32(_) => ValType::I32,
            Val::I64(_) => ValType::I64,
            Val::F32(_) => ValType::F32,
            Val::F64(_) => ValType::F64,
        }
    }

    #[inline]
    pub unsafe fn get_i32_unchecked(&self) -> i32 {
        match self {
            Val::I32(val) => *val,
            _ => unreachable_unchecked(),
        }
    }

    #[inline]
    pub unsafe fn get_i64_unchecked(&self) -> i64 {
        match self {
            Val::I64(val) => *val,
            _ => unreachable_unchecked(),
        }
    }

    #[inline]
    pub unsafe fn get_f32_unchecked(&self) -> f32 {
        match self {
            Val::F32(val) => *val,
            _ => unreachable_unchecked(),
        }
    }

    #[inline]
    pub unsafe fn get_f64_unchecked(&self) -> f64 {
        match self {
            Val::F64(val) => *val,
            _ => unreachable_unchecked(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ImportFunc {
    pub type_index: u32,
    pub offset: u32,
    pub addr: Option<NonNull<c_void>>,
}

#[derive(Debug)]
pub(crate) struct InternalFunc {
    pub type_index: u32,
    pub addr: Option<NonNull<c_void>>,
}

#[derive(Debug, Clone)]
pub(crate) struct VMTable {
    /// offset of type array in store
    /// type: [len x u32] when !indirect
    /// type: ptr when indirect
    pub types: u32,
    /// offset of pointer array in store
    /// type: [len x usize] when !indirect
    /// type: ptr when indirect
    pub ptrs: u32,
    /// index of length in store
    /// only when indirect
    pub len_pos: u32,
    /// indirect: value is accessed via indirect pointer
    /// when initial != maximum or is import or export
    pub indirect: bool,
    /// initial length
    pub initial: u32,
    pub maximum: Option<u32>,
}

#[derive(Debug)]
pub(crate) struct ElementItem {
    pub kind: ElementKind,
    /// index of function.
    /// u32::MAX is null
    pub items: Vec<u32>,
}

#[derive(Debug)]
pub(crate) enum ElementKind {
    Active {
        index: u32,
        offset: Offset,
    },
    /// wasm 2.0 reference-types
    /// used by ref.func
    Declared,
    /// wasm 2.0 bulk-memory-operations
    /// used by table.init
    Passive,
}

#[derive(Debug)]
/// A instance time const i32 value
pub(crate) enum Offset {
    /// A i32.const value
    Const(u32),
    /// A global.get value
    /// This store the index of global
    Global(u32),
}

#[derive(Debug)]
pub(crate) struct DataItem {
    pub kind: DataKind,
    pub data: &'static [u8],
}

#[derive(Debug)]
pub(crate) enum DataKind {
    Active {
        offset: Offset,
    },
    /// wasm 2.0 bulk-memory-operations
    /// used by memory.init
    Passive,
}

#[derive(Debug)]
pub(crate) struct CustomSection {
    pub name: &'static str,
    pub data: &'static [u8],
}
