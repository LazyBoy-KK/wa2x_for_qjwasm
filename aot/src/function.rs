use color_eyre::eyre::{bail, Result};
use inkwell::{
    basic_block::BasicBlock,
    values::{BasicValueEnum, FloatValue, FunctionValue, IntValue, PointerValue},
};
use wasmparser::{FuncType, ValType};

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub enum FrameValue<'ctx> {
    I32(IntValue<'ctx>),
    I64(IntValue<'ctx>),
    F32(FloatValue<'ctx>),
    F64(FloatValue<'ctx>),
    // V128
    // Ref
}

impl<'ctx> FrameValue<'ctx> {
    pub(crate) fn ty(&self) -> ValType {
        match self {
            FrameValue::I32(_) => ValType::I32,
            FrameValue::I64(_) => ValType::I64,
            FrameValue::F32(_) => ValType::F32,
            FrameValue::F64(_) => ValType::F64,
        }
    }
    pub(crate) fn into_val(self) -> BasicValueEnum<'ctx> {
        match self {
            FrameValue::I32(int) => int.into(),
            FrameValue::I64(int) => int.into(),
            FrameValue::F32(float) => float.into(),
            FrameValue::F64(float) => float.into(),
        }
    }
    pub(crate) fn get_i32(self) -> Result<IntValue<'ctx>> {
        match self {
            FrameValue::I32(int) => Ok(int),
            _ => bail!("mismatch frame type"),
        }
    }
    pub(crate) fn get_i64(self) -> Result<IntValue<'ctx>> {
        match self {
            FrameValue::I64(int) => Ok(int),
            _ => bail!("mismatch frame type"),
        }
    }
    pub(crate) fn get_f32(self) -> Result<FloatValue<'ctx>> {
        match self {
            FrameValue::F32(float) => Ok(float),
            _ => bail!("mismatch frame type"),
        }
    }
    pub(crate) fn get_f64(self) -> Result<FloatValue<'ctx>> {
        match self {
            FrameValue::F64(float) => Ok(float),
            _ => bail!("mismatch frame type"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum BlockInstType {
    Root,
    Block,
    If,
    Else,
    Loop,
}

pub struct FunctionContext<'ctx> {
    // 因为local.set这个指令, local必须是一个左值
    pub(crate) local: Vec<(PointerValue<'ctx>, ValType)>,
    pub(crate) frame: Vec<FrameValue<'ctx>>,
    pub(crate) blocks: Vec<BasicBlock<'ctx>>,
    pub(crate) block_stack: Vec<(usize, BlockInstType)>,
    pub(crate) ptr: FunctionValue<'ctx>,
    pub(crate) ty: FuncType,
}
