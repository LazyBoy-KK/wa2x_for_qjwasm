/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

use color_eyre::{eyre::ContextCompat, Result};
use inkwell::{
    builder::Builder,
    context::Context as LLVMContext,
    module::Module,
    types::BasicTypeEnum,
    values::{GlobalValue, PointerValue},
    AddressSpace,
};
use wasmparser::{Global, MemoryType, ValType};

pub trait Store<'ctx> {
    fn use_first_param(&self) -> bool;
    fn set_first_param(&self) -> bool;
    fn create_global<'module>(
        &mut self,
        module: &Module<'ctx>,
        index: usize,
        global: &Global<'module>,
    ) -> Result<()>;
    fn get_global(&self, index: u32) -> Option<(PointerValue<'ctx>, ValType)>;
    fn create_memory(&mut self, module: &Module<'ctx>, mem: MemoryType) -> Result<()>;
    fn get_memory_base(&mut self, builder: &Builder<'ctx>) -> Result<PointerValue<'ctx>>;
    fn get_memory_size(&mut self, builder: &Builder<'ctx>) -> Result<PointerValue<'ctx>>;
}

pub struct FirstParamStore<'ctx> {
    pub(crate) ctx: &'ctx LLVMContext,
}

impl<'ctx> Store<'ctx> for FirstParamStore<'ctx> {
    fn use_first_param(&self) -> bool {
        true
    }
    fn set_first_param(&self) -> bool {
        todo!()
    }
    fn create_global<'module>(
            &mut self,
            module: &Module<'ctx>,
            index: usize,
            global: &Global<'module>,
        ) -> Result<()> {
        todo!()
    }
    fn get_global(&self, index: u32) -> Option<(PointerValue<'ctx>, ValType)> {
        todo!()
    }
    fn create_memory(&mut self, module: &Module<'ctx>, mem: MemoryType) -> Result<()> {
        todo!()
    }
    fn get_memory_base(&mut self, builder: &Builder<'ctx>) -> Result<PointerValue<'ctx>> {
        todo!()
    }
    fn get_memory_size(&mut self, builder: &Builder<'ctx>) -> Result<PointerValue<'ctx>> {
        todo!()
    }
}

pub struct GlobalStore<'ctx> {
    pub(crate) ctx: &'ctx LLVMContext,
    pub(crate) global: Vec<(GlobalValue<'ctx>, ValType)>,
    pub(crate) memory_base: Option<GlobalValue<'ctx>>,
    pub(crate) memory_size: Option<GlobalValue<'ctx>>,
}

impl<'ctx> GlobalStore<'ctx> {
    pub fn new(ctx: &'ctx LLVMContext) -> GlobalStore<'ctx> {
        Self {
            ctx,
            global: vec![],
            memory_base: None,
            memory_size: None,
        }
    }
}

impl<'ctx> Store<'ctx> for GlobalStore<'ctx> {
    fn use_first_param(&self) -> bool {
        false
    }
    fn set_first_param(&self) -> bool {
        todo!()
    }
    fn create_global<'module>(
        &mut self,
        module: &Module<'ctx>,
        index: usize,
        global: &Global<'module>,
    ) -> Result<()> {
        let ty = global.ty.content_type;
        let llvm_ty = map_wasm_type(self.ctx, ty);
        let val = module.add_global(llvm_ty, None, &format!("global{}", index));
        // FIXME: Elf only!
        val.set_visibility(inkwell::GlobalVisibility::Protected);
        val.set_constant(!global.ty.mutable);
        val.set_alignment(8);
        self.global.push((val, ty));
        Ok(())
    }
    fn get_global(&self, index: u32) -> Option<(PointerValue<'ctx>, ValType)> {
        let (global, ty) = self.global.get(index as usize)?.to_owned();
        Some((global.as_pointer_value(), ty))
    }
    fn create_memory(&mut self, module: &Module<'ctx>, mem: MemoryType) -> Result<()> {
        if mem.memory64 {
            todo!("unimplemented phase 1 proposal: memory64")
        }
        if self.memory_base.is_some() {
            todo!("unimplemented phase 1 proposal: multi-memory")
        }
        let base = module.add_global(self.ctx.i64_type(), None, "memory_base");
        base.set_visibility(inkwell::GlobalVisibility::Protected);
        let size = module.add_global(self.ctx.i32_type(), None, "memory_size");
        size.set_visibility(inkwell::GlobalVisibility::Protected);
        self.memory_base = Some(base);
        self.memory_size = Some(size);
        Ok(())
    }
    fn get_memory_base(&mut self, builder: &Builder<'ctx>) -> Result<PointerValue<'ctx>> {
        let mem_base_ptr = self.memory_base.clone().context("don't have memory")?;
        let val = builder
            .build_load(
                self.ctx.i64_type(),
                mem_base_ptr.as_pointer_value(),
                "memory_base_ptr",
            )
            .into_int_value();
        let ptr_ty = self.ctx.i8_type().ptr_type(AddressSpace::default());
        let val = builder.build_int_to_ptr(val, ptr_ty, "memory_base");
        Ok(val)
    }
    fn get_memory_size(&mut self, builder: &Builder<'ctx>) -> Result<PointerValue<'ctx>> {
        Ok(self.memory_size.context("memory.size")?.as_pointer_value())
    }
}
