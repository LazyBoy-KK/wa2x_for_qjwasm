/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */
use crate::function::FrameValue;
use inkwell::context::Context as LLVMContext;
use inkwell::values::FunctionValue;
use wasmparser::{FuncType, ValType};

#[derive(Debug, Clone)]
pub struct ImportFunc<'ctx> {
    pub(crate) ty: FuncType,
    /// linked through store instead of system PLT/GOT
    pub(crate) indirect: bool,
    /// index of ptr in store
    pub(crate) index: u32,
    pub(crate) ptr: FunctionValue<'ctx>,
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
    /// index of memory_base in store.
    /// type: ptr
    pub(crate) memory_base: u32,
    /// index of page_num in store.
    /// type: u32 for wasm32.
    pub(crate) page_num: u32, // index in store.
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
}

impl Val {
    pub fn to_frame_value<'ctx>(&self, ctx: &'ctx LLVMContext) -> FrameValue<'ctx> {
        match self {
            Val::I32(i) => FrameValue::I32(ctx.i32_type().const_int(*i as _, false)),
            Val::I64(i) => FrameValue::I64(ctx.i64_type().const_int(*i as _, false)),
            Val::F32(f) => FrameValue::F32(ctx.f32_type().const_float(*f as _)),
            Val::F64(f) => FrameValue::F64(ctx.f64_type().const_float(*f))
        }
    }
}

#[derive(Debug)]
pub enum AOTGlobal {
    Mut(StoreGlobal),
    Const(Val),
    ConstImport(StoreGlobal)
}

#[derive(Debug)]
pub struct StoreGlobal {
    /// index of this global in store
    pub(crate) index: u32,
    /// type of this global
    pub(crate) ty: ValType,
    /// this global is import or export and mutable
    pub(crate) indirect: bool,
}

#[derive(Debug, Clone)]
// TODO: only funcref (nullable function reference) is supported
pub struct AOTTable {
    /// index of type array in store
    pub(crate) types: u32, // [len x i32]
    /// index of pointer array in store
    pub(crate) ptrs: u32, // [len x ptr]
    /// index of length in store
    /// only when indirect
    pub(crate) len: u32,
    /// indirect: value is accessed via indirect pointer
    /// when initial != maximum or is import or export
    pub(crate) indirect: bool,
    pub(crate) initial: u32,
}
