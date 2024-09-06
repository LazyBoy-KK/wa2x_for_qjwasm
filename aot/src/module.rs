// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{fmt::Debug, ops::Index};

use indexmap::IndexSet;
use inkwell::{
    context::Context as LLVMContext, types::VectorType, values::FunctionValue, AddressSpace,
};
use wasmparser::{ConstExpr, DataKind, ElementItems, ElementKind, FuncType, RefType, ValType, V128};

use crate::{
    driver::Linkage,
    function::{FrameValue, RefValue},
};

pub(crate) const VMFUNCREF_NATIVE_CALL: u32 = 0;
pub(crate) const VMFUNCREF_VMCTX: u32 = 1;
pub(crate) const VMFUNCREF_TYPE_INDEX: u32 = 2;
pub(crate) const VMFUNCREF_OFFSET: u32 = 2;
pub(crate) const VMFUNCREF_CALLER: u32 = 4;
pub(crate) const VMARRAY_CALL_CONTEXT_TRAMPOLINE: u32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VmctxOffset(u32);

impl VmctxOffset {
    pub fn get(&self) -> u32 {
        self.0
    }

    pub fn undef() -> Self {
        Self(u32::MAX)
    }

    pub fn new(index: u32) -> Self {
        Self(index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TypeIndex(u32);

impl TypeIndex {
    pub fn get32(&self) -> u32 {
        self.0
    }

    pub fn get(&self) -> usize {
        self.0 as _
    }

    pub fn new(index: u32) -> Self {
        Self(index)
    }
}

#[derive(Debug)]
pub struct TypeMaps {
    func_types: IndexSet<FuncType>,
    type_index: Vec<TypeIndex>,
}

impl Index<TypeIndex> for TypeMaps {
    type Output = FuncType;

    fn index(&self, index: TypeIndex) -> &Self::Output {
        &self.func_types[index.get()]
    }
}

impl Index<u32> for TypeMaps {
    type Output = FuncType;

    fn index(&self, index: u32) -> &Self::Output {
        let index = self.type_index[index as usize];
        &self[index]
    }
}

impl TypeMaps {
    pub fn new() -> Self {
        Self {
            func_types: IndexSet::new(),
            type_index: Vec::new(),
        }
    }

    pub fn insert(&mut self, ty: FuncType) -> bool {
        let (index, inserted) = self.func_types.insert_full(ty.clone());
        self.type_index.push(TypeIndex::new(index as _));
        inserted
    }

    pub fn len(&self) -> usize {
        self.func_types.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &FuncType> {
        self.func_types.iter()
    }

    pub fn map_type(&self, index: u32) -> TypeIndex {
        self.type_index[index as usize]
    }
}

#[derive(Debug, Clone)]
pub struct ImportFunc<'ctx> {
    /// type of this function
    pub(crate) ty: FuncType,
    /// linkage mode
    pub(crate) linkage: Linkage,
    /// the index of address in vmctx
    pub(crate) index: VmctxOffset,
    /// the function value of PLT
    pub(crate) ptr: FunctionValue<'ctx>,
    /// index of type
    pub(crate) ty_index: TypeIndex,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MemoryVisibility {
    /// memory is not shared (in threads proposal) and not import or export
    Private,
    /// memory is import, but is not shared (in threads proposal)
    Import,
    /// memory is both import, export and shared (in threads proposal)
    Shared,
}

#[derive(Debug)]
pub struct AOTMemory {
    /// index of memory_base in vmctx struct.
    /// type: ptr
    pub(crate) memory_base: VmctxOffset,
    /// index of page_num in vmctx struct.
    /// type: u32 for wasm32.
    pub(crate) page_num: VmctxOffset,
    /// index of maximum in vmctx struct.
    /// type: u32 for wasm32.
    /// Only when vis == Private
    pub(crate) maximum: VmctxOffset,
    /// index of softmmu in vmctx struct.
    /// type: array of u32 or u64
    pub(crate) softmmu: VmctxOffset,
    /// how to access page_num
    /// Private: page_num is u32
    /// Export: page_num is &mut u32
    /// Shared: page_num is &AtomicU32
    pub(crate) vis: MemoryVisibility,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Val {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    V128(V128),
    Null(RefType),
}

impl Val {
    pub fn as_frame_value<'ctx>(&self, ctx: &'ctx LLVMContext) -> FrameValue<'ctx> {
        match self {
            Val::I32(i) => FrameValue::I32(ctx.i32_type().const_int(*i as _, false)),
            Val::I64(i) => FrameValue::I64(ctx.i64_type().const_int(*i as _, false)),
            Val::F32(f) => FrameValue::F32(ctx.f32_type().const_float(*f as _)),
            Val::F64(f) => FrameValue::F64(ctx.f64_type().const_float(*f)),
            Val::V128(v) => FrameValue::V128({
                let vals = v
                    .bytes()
                    .iter()
                    .map(|&x| ctx.i8_type().const_int(x as _, false))
                    .collect::<Vec<_>>();
                VectorType::const_vector(&vals)
            }),
            Val::Null(ty) => FrameValue::Ref(RefValue::new(
                *ty,
                ctx.ptr_type(AddressSpace::default()).const_null(),
            )),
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

#[derive(Debug)]
pub enum AOTGlobal<'wasm> {
    Defined(DefinedGlobal<'wasm>),
    Const(Val),
}

#[derive(Debug)]
pub struct DefinedGlobal<'wasm> {
    /// index of this global in vmctx struct
    pub(crate) index: VmctxOffset,
    /// type of this global
    pub(crate) ty: ValType,
    /// Whether or not the global is mutable.
    pub mutable: bool,
    /// the constant initializer expression of this global
    /// simple expression like *.const for const global is stored as
    /// AOTGlobal::Const(Val) import global don't have initializer
    pub(crate) init: Option<ConstExpr<'wasm>>,
}

impl<'wasm> DefinedGlobal<'wasm> {
    /// true: index is *mut Val
    /// false: index is Val
    pub fn indirect(&self) -> bool {
        self.mutable && self.import()
    }

    /// Whether or not the global is import.
    pub fn import(&self) -> bool {
        self.init.is_none()
    }
}

#[derive(Debug, Clone)]
pub struct AOTTable {
    /// index of table item array in vmctx struct
    pub(crate) index: VmctxOffset,
    /// index of pointer to length in vmctx struct
    /// only when indirect
    pub(crate) len_ptr: VmctxOffset,
    /// this table is import
    pub(crate) import: bool,
    /// indirect: table is accessed via indirect pointer
    /// indirect is true when table is import or export,
    /// and if funcref is enabled, when initial != maximum
    /// true: index is pointer to {ptr,ptr,ptr}
    /// false: index is [{ptr,ptr,ptr} x i32]
    pub(crate) indirect: bool,
    /// initial size of this table
    /// maximum of this table if !indirect
    pub(crate) initial: u32,
    /// maximum size of this table
    pub maximum: Option<u32>,
    /// type of value
    pub(super) ty: RefType,
    /// whether or not the table is mutable
    /// indirect table is not immutable.
    /// immutable table is not allowed to grow and set
    pub(crate) immutable: bool,
}

impl AOTTable {
    pub fn ty(&self) -> wasmparser::TableType {
        wasmparser::TableType {
            element_type: self.ty,
            initial: self.initial as _,
            maximum: self.maximum.map(|x| x as _),
            table64: false,
            shared: false,
        }
    }
}

#[derive(Clone)]
pub struct AOTElem<'wasm> {
    pub(crate) kind: ElementKind<'wasm>,
    pub(crate) len: u32,
    pub(crate) items: ElementItems<'wasm>,
    pub(crate) init: Option<FunctionValue<'wasm>>,
}

impl Debug for AOTElem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self.kind {
            ElementKind::Active { .. } => "Active",
            ElementKind::Passive => "Passive",
            ElementKind::Declared => "Declared",
        };
        f.debug_struct("AOTElem").field("kind", &msg).finish()
    }
}

#[derive(Clone)]
pub struct AOTData<'wasm> {
    pub(crate) kind: DataKind<'wasm>,
    pub(crate) data: &'wasm [u8],
    pub(crate) init: Option<FunctionValue<'wasm>>,
}

impl Debug for AOTData<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self.kind {
            DataKind::Active { .. } => "Active",
            DataKind::Passive => "Passive",
        };
        f.debug_struct("AOTData").field("kind", &msg).finish()
    }
}
