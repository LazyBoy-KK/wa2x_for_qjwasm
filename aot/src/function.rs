// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{cell::OnceCell, fmt::Display};

use color_eyre::eyre::{bail, Result};
use inkwell::{
    basic_block::BasicBlock,
    values::{
        BasicValueEnum, FloatValue, FunctionValue, InstructionValue, IntValue, PhiValue,
        PointerValue, VectorValue,
    },
};
use wasmparser::{FuncType, Operator, RefType, ValType};

use crate::{ensure, ModuleContext};

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum FrameValue<'ctx> {
    I32(IntValue<'ctx>),
    I64(IntValue<'ctx>),
    F32(FloatValue<'ctx>),
    F64(FloatValue<'ctx>),
    V128(VectorValue<'ctx>),
    Ref(RefValue<'ctx>),
    Block(Box<BlockFrameItem<'ctx>>),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct RefValue<'ctx> {
    // a thin pointer
    pub ptr: PointerValue<'ctx>,
    // funcref: Option<NonNull<VMFuncRef>> (*mut VMFuncRef)
    // extenref: Option<Stored<T>> (Option<(NonZero<u32>, u32)>)
    pub ty: RefType,
}

impl<'ctx> RefValue<'ctx> {
    pub fn new(ty: RefType, ptr: PointerValue<'ctx>) -> RefValue<'ctx> {
        Self { ptr, ty }
    }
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
                if b.unreachable {
                    write!(f, "'")?;
                }
                write!(f, "{}", b.inst)
            }
            FrameValue::Ref(r) => {
                write!(f, "{:?})", r.ty)
            }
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
            FrameValue::Ref(r) => ValType::Ref(r.ty),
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
            FrameValue::Ref(r) => r.ptr.into(),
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

    pub(crate) fn get_ref(self) -> Result<RefValue<'ctx>> {
        match self {
            FrameValue::Ref(r) => Ok(r),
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
    Func {
        results: Vec<PhiValue<'ctx>>,
        return_block: BasicBlock<'ctx>,
    },
    Block {
        results: Vec<PhiValue<'ctx>>,
    },
    If {
        params: Vec<FrameValue<'ctx>>,
        results: Vec<PhiValue<'ctx>>,
        else_block: BasicBlock<'ctx>,
    },
    Else {
        results: Vec<PhiValue<'ctx>>,
    },
    Loop {
        params: Vec<PhiValue<'ctx>>,
        entry_label: BasicBlock<'ctx>,
    },
}

impl<'ctx> Display for BlockInstType<'ctx> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlockInstType::Func { .. } => write!(f, "func"),
            BlockInstType::Block { .. } => write!(f, "block"),
            BlockInstType::If { .. } => write!(f, "if"),
            BlockInstType::Else { .. } => write!(f, "else"),
            BlockInstType::Loop { .. } => write!(f, "loop"),
        }
    }
}

/// Used in br_table wasm instruction
#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub struct SwitchInst<'ctx> {
    /// the llvm switch instruction
    pub(crate) inst: InstructionValue<'ctx>,
    /// None means default branch
    pub(crate) br_idx: Option<u32>,
    /// total number of branches + 1 (default branch)
    pub(crate) total: u32,
}

/// Used in br_if wasm instruction
#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub struct CondBranch<'ctx> {
    /// the llvm conditional branch instruction
    pub(crate) inst: InstructionValue<'ctx>,
    /// true: jump target
    /// false: fallthrough target
    pub(crate) is_then: bool,
}

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub enum BrInst<'ctx> {
    Branch(CondBranch<'ctx>),
    Switch(SwitchInst<'ctx>),
}

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub struct BlockFrameItem<'ctx> {
    pub(crate) inst: BlockInstType<'ctx>,
    /// block type
    ty: FuncType,
    /// llvm basic block for this wasm block
    blocks: Vec<BasicBlock<'ctx>>,
    /// last basic block is unreachable block
    unreachable: bool,
    /// conditional branch need to be weighted when jump into last basic block
    pub(crate) br_inst: Vec<BrInst<'ctx>>,
}

pub struct FunctionContext<'ctx> {
    pub(crate) locals: Vec<(PointerValue<'ctx>, ValType)>,
    pub(crate) frames: Vec<FrameValue<'ctx>>,
    block_stack: Vec<usize>,
    pub(crate) ptr: FunctionValue<'ctx>,
    pub(crate) ty: FuncType,
    pub(crate) memory_base: OnceCell<PointerValue<'ctx>>,
    // current function is init function
    pub(crate) is_init: bool,
}

impl<'ctx> FunctionContext<'ctx> {
    pub fn new(
        entry_block: BasicBlock<'ctx>,
        return_block: BasicBlock<'ctx>,
        results: Vec<PhiValue<'ctx>>,
        ty: FuncType,
        ptr: FunctionValue<'ctx>,
    ) -> Self {
        let frame_item = BlockFrameItem {
            inst: BlockInstType::Func {
                results,
                return_block,
            },
            ty: ty.clone(),
            blocks: vec![entry_block],
            unreachable: false,
            br_inst: vec![],
        };
        FunctionContext {
            locals: vec![],
            frames: vec![FrameValue::Block(Box::new(frame_item))],
            block_stack: vec![0],
            ptr,
            ty,
            memory_base: OnceCell::new(),
            is_init: false,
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
            "depth out of bound: {} of {:?}", depth, self.block_stack
        );
        let frame = self.block_stack[self.block_stack.len() - (depth as usize + 1)];
        self.frames.get_mut(frame).unwrap().as_block_mut()
    }

    pub fn get_block_frame_ty(&self, depth: u32) -> Result<&FuncType> {
        Ok(&self.get_block_frame(depth)?.ty)
    }

    pub fn block_depth(&self) -> usize {
        self.block_stack.len()
    }

    pub fn get_block(&self, depth: u32) -> Result<BasicBlock<'ctx>> {
        Ok(*self.get_block_frame(depth)?.blocks.last().unwrap())
    }

    pub fn last_block(&self) -> BasicBlock<'ctx> {
        *self.get_block_frame(0).unwrap().blocks.last().unwrap()
    }

    pub fn last_frame_name(&self) -> &'static str {
        match &self.get_block_frame(0).unwrap().inst {
            BlockInstType::Func { .. } => "func",
            BlockInstType::Block { .. } => "block",
            BlockInstType::If { .. } => "if",
            BlockInstType::Else { .. } => "else",
            BlockInstType::Loop { .. } => "loop",
        }
    }

    pub fn last_block_is_unreachable(&self) -> bool {
        self.get_block_frame(0).unwrap().unreachable
    }

    /// This function create a new wasm block frame (block/loop/if)
    /// this_block: entry basic block of this new wasm block
    /// then_block: new basic block of last wasm block
    pub fn enter_block(
        &mut self,
        inst: BlockInstType<'ctx>,
        ty: FuncType,
        this_block: BasicBlock<'ctx>,
        then_block: BasicBlock<'ctx>,
    ) -> Result<()> {
        ensure!(
            !self.last_block_is_unreachable(),
            "try to create real block in unreachable state"
        );
        let current = self.frames.len();
        let frame_index = current - ty.params().len();
        self.frames.insert(
            frame_index,
            FrameValue::Block(Box::new(BlockFrameItem {
                inst,
                ty,
                blocks: vec![this_block],
                unreachable: false,
                br_inst: vec![],
            })),
        );
        let frame_item = self.get_block_frame_mut(0).unwrap();
        frame_item.blocks.push(then_block);
        frame_item.br_inst.clear();
        self.block_stack.push(frame_index);
        Ok(())
    }

    /// This function append new llvm basic block to block of top wasm frame
    pub fn append_basic_block_to_frame(&mut self, block: BasicBlock<'ctx>) {
        let frame_item = self.get_block_frame_mut(0).unwrap();
        frame_item.blocks.push(block);
        frame_item.br_inst.clear();
    }

    pub fn enter_unreachable_state(&mut self) {
        self.get_block_frame_mut(0).unwrap().unreachable = true;
    }

    pub fn add_phi_incoming(
        &self,
        phi: &[PhiValue<'ctx>],
        ty: &[ValType],
        incoming_block: BasicBlock<'ctx>,
    ) -> Result<()> {
        let frame_base = self.frames.len() - ty.len();
        Self::add_frames_to_phi_incoming(phi, &self.frames[frame_base..], ty, incoming_block)
    }

    pub fn add_frames_to_phi_incoming(
        phi: &[PhiValue<'ctx>],
        frames: &[FrameValue<'ctx>],
        ty: &[ValType],
        incoming_block: BasicBlock<'ctx>,
    ) -> Result<()> {
        ensure!(phi.len() == ty.len(), "frame type mismatch");
        ensure!(frames.len() == ty.len(), "frame type mismatch");
        for i in 0..ty.len() {
            ensure!(ty[i] == frames[i].ty(), "frame type mismatch");
            let val: BasicValueEnum<'_> = frames[i].clone().into_val();
            phi[i].add_incoming(&[(&val, incoming_block)])
        }
        Ok(())
    }

    /// only used by visit_else
    pub fn enter_else(&mut self) -> Result<BasicBlock<'ctx>> {
        let frame = self.get_block_frame_mut(0)?;
        let if_inst = std::mem::replace(&mut frame.inst, BlockInstType::Else { results: vec![] });
        let if_blocks = std::mem::take(&mut frame.blocks);
        let if_block = if_blocks.last().unwrap().to_owned();
        let if_unreachable = std::mem::replace(&mut frame.unreachable, false);
        frame.br_inst.clear();
        let BlockInstType::If {
            params,
            results,
            else_block,
        } = if_inst
        else {
            unreachable!()
        };
        frame.blocks.push(else_block);
        let ty = frame.ty.clone();
        if !if_unreachable {
            self.add_phi_incoming(&results, ty.results(), if_block)?;
        }
        let frame = *self.block_stack.last().unwrap();
        self.frames.truncate(frame + 1);
        match &mut self.get_block_frame_mut(0)?.inst {
            BlockInstType::Else {
                results: else_result,
            } => *else_result = results,
            _ => unreachable!(),
        }
        if !ty.params().is_empty() {
            self.frames.extend_from_slice(&params);
        }
        Ok(else_block)
    }

    /// only used by visit_end
    pub fn exit_block(&mut self) -> Result<BlockInstType<'ctx>> {
        let frame_index = self.block_stack.pop().unwrap();
        let frame_results = self.frames[frame_index + 1..].to_owned();
        self.frames.truncate(frame_index + 1);
        let frame = self.frames.pop().unwrap().get_block()?;
        let block = frame.blocks.last().unwrap().to_owned();
        let is_unreachable = frame.unreachable;
        match &frame.inst {
            BlockInstType::Func { results, .. } => {
                if !is_unreachable {
                    ensure!(self.frames.is_empty(), "frame is not balanced");
                    Self::add_frames_to_phi_incoming(
                        results,
                        &frame_results,
                        frame.ty.results(),
                        block,
                    )?;
                }
            }
            BlockInstType::Loop { .. } => {
                if is_unreachable {
                    self.get_block_frame_mut(0)?.unreachable = true;
                    // delete then_block created in ModuleContext::enter_block
                    let blocks = self.get_block_frame_mut(0)?.blocks.pop().unwrap();
                    unsafe { blocks.delete().unwrap() }
                } else {
                    ensure!(
                        frame_results.len() == frame.ty.results().len(),
                        "frame is not balanced"
                    );
                    self.frames.extend_from_slice(&frame_results);
                }
            }
            BlockInstType::Block { results } | BlockInstType::Else { results } => {
                if !is_unreachable {
                    Self::add_frames_to_phi_incoming(
                        results,
                        &frame_results,
                        frame.ty.results(),
                        block,
                    )?;
                }
                let result_ty = frame.ty.results();
                ensure!(result_ty.len() == results.len(), "frame is not balanced");
                for i in 0..results.len() {
                    let val = results[i].as_basic_value();
                    self.frames
                        .push(ModuleContext::basic_value_to_frame(val, result_ty[i])?);
                }
            }
            BlockInstType::If {
                params,
                results,
                else_block,
            } => {
                ensure!(params.len() == results.len(), "frame is not balanced");
                if !is_unreachable {
                    Self::add_frames_to_phi_incoming(
                        results,
                        &frame_results,
                        frame.ty.results(),
                        block,
                    )?;
                }
                Self::add_frames_to_phi_incoming(results, params, frame.ty.results(), *else_block)?;
                let result_ty = frame.ty.results();
                ensure!(result_ty.len() == results.len(), "frame is not balanced");
                for i in 0..results.len() {
                    let val = results[i].as_basic_value();
                    self.frames
                        .push(ModuleContext::basic_value_to_frame(val, result_ty[i])?);
                }
            }
        }
        Ok(frame.inst)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnreachableBlock {
    Block,
    Loop,
    If,
    Else,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnreachableBlockTerminator {
    Else,
    End,
}

/// handle control instruction in unreachable block
pub struct UnreachableCodeVisitor {
    frame_stack: Vec<UnreachableBlock>,
}

impl UnreachableCodeVisitor {
    pub fn new() -> Self {
        Self {
            frame_stack: vec![],
        }
    }

    pub fn handle_operator(&mut self, op: Operator) -> Result<Option<UnreachableBlockTerminator>> {
        match op {
            Operator::Block { .. } => self.frame_stack.push(UnreachableBlock::Block),
            Operator::Loop { .. } => self.frame_stack.push(UnreachableBlock::Loop),
            Operator::If { .. } => self.frame_stack.push(UnreachableBlock::If),
            Operator::Else => {
                let ifb = self.frame_stack.pop();
                if ifb.is_none() {
                    return Ok(Some(UnreachableBlockTerminator::Else));
                } else if ifb == Some(UnreachableBlock::If) {
                    self.frame_stack.push(UnreachableBlock::Else)
                } else {
                    bail!("mismatch frame type")
                }
            }
            Operator::End => {
                let block = self.frame_stack.pop();
                if block.is_none() {
                    return Ok(Some(UnreachableBlockTerminator::End));
                }
            }
            _ => {}
        }
        Ok(None)
    }
}
