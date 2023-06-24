use std::fmt::Display;

use color_eyre::eyre::{bail, Result};
use inkwell::{
    basic_block::BasicBlock,
    values::{BasicValueEnum, FloatValue, FunctionValue, IntValue, PhiValue, PointerValue},
};
use wasmparser::{FuncType, ValType};

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum FrameValue<'ctx> {
    I32(IntValue<'ctx>),
    I64(IntValue<'ctx>),
    F32(FloatValue<'ctx>),
    F64(FloatValue<'ctx>),
    Block(Box<BlockFrameItem<'ctx>>),
    // V128
    // Ref
}

impl<'ctx> std::fmt::Debug for FrameValue<'ctx> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameValue::I32(_) => write!(f, "i32"),
            FrameValue::I64(_) => write!(f, "i64"),
            FrameValue::F32(_) => write!(f, "f32"),
            FrameValue::F64(_) => write!(f, "f64"),
            FrameValue::Block(b) => write!(f, "{}", b.inst)
        }
    }
}

impl<'ctx> FrameValue<'ctx> {
    pub(crate) fn ty(&self) -> ValType {
        match self {
            FrameValue::I32(_) => ValType::I32,
            FrameValue::I64(_) => ValType::I64,
            FrameValue::F32(_) => ValType::F32,
            FrameValue::F64(_) => ValType::F64,
            _ => unreachable!("exception value, found block frame"),
        }
    }
    pub(crate) fn into_val(self) -> BasicValueEnum<'ctx> {
        match self {
            FrameValue::I32(int) => int.into(),
            FrameValue::I64(int) => int.into(),
            FrameValue::F32(float) => float.into(),
            FrameValue::F64(float) => float.into(),
            _ => unreachable!("exception value, found block frame"),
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
    pub(crate) fn get_block(self) -> Result<Box<BlockFrameItem<'ctx>>> {
        match self {
            FrameValue::Block(b) => Ok(b),
            _ => bail!("mismatch frame type"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum BlockInstType<'ctx> {
    Func,
    Block {
        result: Vec<PhiValue<'ctx>>,
    },
    If {
        params: Vec<FrameValue<'ctx>>,
        result: Vec<PhiValue<'ctx>>,
        else_block: BasicBlock<'ctx>,
    },
    Else {
        result: Vec<PhiValue<'ctx>>,
    },
    Loop {
        params: Vec<PhiValue<'ctx>>,
        label: BasicBlock<'ctx>,
    },
    Unreachable {
        last_inst: Box<BlockInstType<'ctx>>
    },
}

impl<'ctx> Display for BlockInstType<'ctx> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlockInstType::Func => write!(f, "func"),
            BlockInstType::Block { .. } => write!(f, "block"),
            BlockInstType::If { .. } => write!(f, "if"),
            BlockInstType::Else { .. } => write!(f, "else"),
            BlockInstType::Loop { .. } => write!(f, "loop"),
            Unreachable => write!(f, "unreachable")
        }
    }
}

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub struct BlockFrameItem<'ctx> {
    pub(crate) inst: BlockInstType<'ctx>,
    pub(crate) frame_ty: FuncType,
    pub(crate) block: BasicBlock<'ctx>,
}

pub struct FunctionContext<'ctx> {
    pub(crate) locals: Vec<(PointerValue<'ctx>, ValType)>,
    pub(crate) frames: Vec<FrameValue<'ctx>>,
    pub(crate) block_stack: Vec<usize>,
    pub(crate) ptr: FunctionValue<'ctx>,
    pub(crate) ty: FuncType,
}
