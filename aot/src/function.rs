// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{cell::OnceCell, fmt::Display};

use crate::{ensure, ModuleContext};
use color_eyre::eyre::{bail, Result};
use inkwell::{
    basic_block::BasicBlock,
    values::{
        BasicValueEnum, FloatValue, FunctionValue, IntValue, PhiValue, PointerValue, VectorValue,
    },
};
use wasmparser::{FuncType, ValType};

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum FrameValue<'ctx> {
    I32(IntValue<'ctx>),
    I64(IntValue<'ctx>),
    F32(FloatValue<'ctx>),
    F64(FloatValue<'ctx>),
    V128(VectorValue<'ctx>),
    Block(Box<BlockFrameItem<'ctx>>),
    // Ref as value: post MVP reference-types
}

impl<'ctx> std::fmt::Debug for FrameValue<'ctx> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameValue::I32(_) => write!(f, "i32"),
            FrameValue::I64(_) => write!(f, "i64"),
            FrameValue::F32(_) => write!(f, "f32"),
            FrameValue::F64(_) => write!(f, "f64"),
            FrameValue::V128(_) => write!(f, "v128"),
            FrameValue::Block(b) => {
                if b.unreachable.is_some() {
                    write!(f, "'")?;
                }
                write!(f, "{}", b.inst)
            },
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
            FrameValue::V128(_) => ValType::V128,
            _ => unreachable!("exception value, found block frame"),
        }
    }

    pub(crate) fn into_val(self) -> BasicValueEnum<'ctx> {
        match self {
            FrameValue::I32(int) => int.into(),
            FrameValue::I64(int) => int.into(),
            FrameValue::F32(float) => float.into(),
            FrameValue::F64(float) => float.into(),
            FrameValue::V128(vector) => vector.into(),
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

    pub(crate) fn get_v128(self) -> Result<VectorValue<'ctx>> {
        match self {
            FrameValue::V128(vector) => Ok(vector),
            _ => bail!("mismatch frame type"),
        }
    }

    pub(crate) fn get_block(self) -> Result<Box<BlockFrameItem<'ctx>>> {
        match self {
            FrameValue::Block(b) => Ok(b),
            _ => bail!("mismatch frame type"),
        }
    }

    pub(crate) fn as_block<'a>(&'a self) -> Result<&'a BlockFrameItem<'ctx>> {
        match self {
            FrameValue::Block(b) => Ok(b),
            _ => bail!("mismatch frame type"),
        }
    }

    pub(crate) fn as_block_mut<'a>(&'a mut self) -> Result<&'a mut BlockFrameItem<'ctx>> {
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
}

impl<'ctx> Display for BlockInstType<'ctx> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlockInstType::Func => write!(f, "func"),
            BlockInstType::Block { .. } => write!(f, "block"),
            BlockInstType::If { .. } => write!(f, "if"),
            BlockInstType::Else { .. } => write!(f, "else"),
            BlockInstType::Loop { .. } => write!(f, "loop"),
        }
    }
}

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub struct BlockFrameItem<'ctx> {
    pub(crate) inst: BlockInstType<'ctx>,
    /// block type
    ty: FuncType,
    /// llvm basic block for this wasm block
    blocks: Vec<BasicBlock<'ctx>>,
    /// basic blocks after this index is unreachable block
    unreachable: Option<usize>,
}

pub struct FunctionContext<'ctx> {
    pub(crate) locals: Vec<(PointerValue<'ctx>, ValType)>,
    pub(crate) frames: Vec<FrameValue<'ctx>>,
    block_stack: Vec<usize>,
    pub(crate) ptr: FunctionValue<'ctx>,
    pub(crate) ty: FuncType,
    pub(crate) memory_base: OnceCell<PointerValue<'ctx>>,
}

impl<'ctx> FunctionContext<'ctx> {
    pub fn new(entry_block: BasicBlock<'ctx>, ty: FuncType, ptr: FunctionValue<'ctx>) -> Self {
        let frame_item = BlockFrameItem {
            inst: BlockInstType::Func,
            ty: ty.clone(),
            blocks: vec![entry_block],
            unreachable: None,
        };
        FunctionContext {
            locals: vec![],
            frames: vec![FrameValue::Block(Box::new(frame_item))],
            block_stack: vec![0],
            ptr,
            ty,
            memory_base: OnceCell::new(),
        }
    }

    pub fn get_block_frame<'a>(&'a self, depth: u32) -> Result<&'a BlockFrameItem<'ctx>> {
        ensure!(
            (depth as usize) < self.block_stack.len(),
            "depth out of bound"
        );
        let frame = self.block_stack[self.block_stack.len() - (depth as usize + 1)];
        self.frames.get(frame).unwrap().as_block()
    }

    pub fn get_block_frame_mut<'a>(
        &'a mut self,
        depth: u32,
    ) -> Result<&'a mut BlockFrameItem<'ctx>> {
        ensure!(
            (depth as usize) < self.block_stack.len(),
            "depth out of bound"
        );
        let frame = self.block_stack[self.block_stack.len() - (depth as usize + 1)];
        self.frames.get_mut(frame).unwrap().as_block_mut()
    }

    pub fn get_block_frame_ty<'a>(&'a self, depth: u32) -> Result<&'a FuncType> {
        Ok(&self.get_block_frame(depth)?.ty)
    }

    pub fn block_depth(&self) -> usize {
        self.block_stack.len()
    }

    pub fn block_is_unreachable(&self, depth: u32) -> Result<bool> {
        Ok(self.get_block_frame(0)?.unreachable.is_some())
    }

    pub fn get_block(&self, depth: u32) -> Result<BasicBlock<'ctx>> {
        Ok(*self.get_block_frame(depth)?.blocks.last().unwrap())
    }

    pub fn last_block(&self) -> BasicBlock<'ctx> {
        *self.get_block_frame(0).unwrap().blocks.last().unwrap()
    }

    pub fn last_frame_name(&self) -> &'static str {
        match &self.get_block_frame(0).unwrap().inst {
            BlockInstType::Func => "func",
            BlockInstType::Block { .. } => "block",
            BlockInstType::If { .. } => "if",
            BlockInstType::Else { .. } => "else",
            BlockInstType::Loop { .. } => "loop",
        }
    }

    pub fn last_block_is_unreachable(&self) -> bool {
        self.block_is_unreachable(0).unwrap()
    }

    /// This function create a new wasm block frame
    /// this_block: entry basic block of this new wasm block
    /// then_block: new basic block of last wasm block
    pub fn enter_block(
        &mut self,
        inst: BlockInstType<'ctx>,
        ty: FuncType,
        this_block: BasicBlock<'ctx>,
        then_block: BasicBlock<'ctx>,
    ) {
        let is_unreachable = self.last_block_is_unreachable();
        let current = self.frames.len();
        let frame_index = current - ty.params().len();
        let unreachable = if is_unreachable { Some(0) } else { None };
        self.frames.insert(
            frame_index,
            FrameValue::Block(Box::new(BlockFrameItem {
                inst,
                ty,
                blocks: vec![this_block],
                unreachable,
            })),
        );
        self.get_block_frame_mut(0).unwrap().blocks.push(then_block);
        self.block_stack.push(frame_index);
    }

    /// This function append new llvm basic block to depth wasm block frame
    pub fn append_basic_block(&mut self, depth: u32, block: BasicBlock<'ctx>) {
        self.get_block_frame_mut(0).unwrap().blocks.push(block);
    }

    pub fn append_unreachable_block(&mut self, block: BasicBlock<'ctx>) {
        let frame = self.get_block_frame_mut(0).unwrap();
        if frame.unreachable.is_none() {
            frame.unreachable = Some(frame.blocks.len());
        }
        frame.blocks.push(block)
    }

    /// only used by visit_else
    pub fn enter_else(&mut self) -> Result<(BasicBlock<'ctx>, bool)> {
        let frame = self.get_block_frame_mut(0)?;
        let if_inst = std::mem::replace(&mut frame.inst, BlockInstType::Else { result: vec![] });
        let if_blocks = std::mem::replace(&mut frame.blocks, vec![]);
        let if_block = if_blocks.last().unwrap().to_owned();
        let if_unreachable = std::mem::replace(&mut frame.unreachable, None);
        let BlockInstType::If {
            params,
            result,
            else_block,
        } = if_inst
        else {
            unreachable!()
        };
        if let Some(idx) = if_unreachable {
            for b in if_blocks[idx..].into_iter() {
                b.remove_from_function().unwrap()
            }
        }
        frame.blocks.push(else_block);
        let ty = frame.ty.clone();
        // unreachable if block in unreachable block
        if if_unreachable == Some(0) {
            frame.unreachable = Some(0);
            return Ok((else_block, true));
        }
        if !ty.results().is_empty() {
            let frame_base = self.frames.len() - result.len();
            if if_unreachable.is_none() {
                for i in 0..result.len() {
                    let val = self.frames[frame_base + i].clone().into_val();
                    result[i].add_incoming(&[(&val, if_block)]);
                }
            }
            let frame = *self.block_stack.last().unwrap();
            self.frames.truncate(frame + 1);
            match &mut self.get_block_frame_mut(0)?.inst {
                BlockInstType::Else {
                    result: else_result,
                } => *else_result = result,
                _ => unreachable!(),
            }
        }
        if !ty.params().is_empty() {
            self.frames.extend_from_slice(&params);
        }
        Ok((else_block, if_unreachable.is_some()))
    }

    /// only used by visit_end
    pub fn exit_block(&mut self) -> Result<(BlockInstType<'ctx>, bool)> {
        let frame_index = self.block_stack.pop().unwrap();
        let results = self.frames[frame_index + 1..].to_owned();
        self.frames.truncate(frame_index + 1);
        let frame = self.frames.pop().unwrap().get_block()?;
        let block = frame.blocks.last().unwrap().to_owned();
        let is_unreachable = frame.unreachable.is_some();
        if let Some(idx) = frame.unreachable {
            for b in frame.blocks[idx..].into_iter() {
                b.remove_from_function().unwrap();
            }
        }
        match &frame.inst {
            BlockInstType::Func => {
                if !is_unreachable {
                    self.frames.extend_from_slice(&results);
                }
            }
            BlockInstType::Loop { params, label } => {
                if is_unreachable {
                    let then = self.get_block_frame_mut(0)?;
                    let unreachable = Some(then.blocks.len() - 1);
                    then.unreachable = unreachable;
                } else {
                    ensure!(
                        results.len() == frame.ty.results().len(),
                        "frame is not balanced"
                    );
                    self.frames.extend_from_slice(&results);
                }
            }
            BlockInstType::Block { result } | BlockInstType::Else { result } => {
                if !is_unreachable {
                    ensure!(results.len() == result.len(), "frame is not balanced");
                    for i in 0..result.len() {
                        let val = results[i].clone().into_val();
                        result[i].add_incoming(&[(&val, block)]);
                    }
                }
                if !(frame.unreachable == Some(0)) {
                    let result_ty = frame.ty.results();
                    ensure!(result_ty.len() == result.len(), "frame is not balanced");
                    for i in 0..result.len() {
                        let val = result[i].as_basic_value();
                        self.frames
                            .push(ModuleContext::basic_value_to_frame(val, result_ty[i])?);
                    }
                }
            }
            BlockInstType::If {
                params,
                result,
                else_block,
            } => {
                ensure!(
                    params.is_empty(),
                    "missing else branch for if block with params"
                );
                ensure!(
                    result.is_empty(),
                    "missing else branch for if block with result"
                );
                if (!is_unreachable) && (!results.is_empty()) {
                    bail!("frame is not balanced");
                }
            }
        }
        Ok((frame.inst, is_unreachable))
    }
}
