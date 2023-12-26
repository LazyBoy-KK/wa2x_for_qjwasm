// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2023 胡昀霏.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![allow(unused_variables)]
#![feature(once_cell_try)]
#![feature(iterator_try_collect)]

use std::{cell::OnceCell, collections::HashMap};

pub use color_eyre::eyre::Report as Error;
use color_eyre::eyre::{anyhow, bail, ensure, ContextCompat, Result};

mod driver;
mod function;
mod module;
mod utils;
mod wasm;

pub use driver::{
    CodeGenContext, CodeGenOptions, CompileOptions, EnvOs, Format, Linkage, MemoryMode,
    ParsedCodeGenOptions, PointerWidth, VMContextMode,
};
use function::{BlockFrameItem, BlockInstType, FrameValue, FunctionContext};
pub use inkwell;
use inkwell::{
    attributes::{Attribute, AttributeLoc},
    basic_block::BasicBlock,
    builder::Builder,
    context::Context as LLVMContext,
    intrinsics::Intrinsic,
    module::Module,
    types::{BasicMetadataTypeEnum, BasicTypeEnum, FunctionType, PointerType, StructType},
    values::{
        BasicMetadataValueEnum, BasicValueEnum, FunctionValue, IntValue, PhiValue, PointerValue,
    },
    AddressSpace, FloatPredicate, IntPredicate,
};
pub use llvm_sys;
use module::*;
use wasmparser::{
    BlockType, BrTable, Export, ExternalKind, FuncType, Global, GlobalType, HeapType, Ieee32,
    Ieee64, LocalsReader, MemArg, MemoryType, Operator, OperatorsReader, RefType, Table, TableType,
    ValType, VisitOperator, V128,
};

#[derive(Debug, Default)]
pub struct Builtin<'ctx> {
    wasm_trap: OnceCell<FunctionValue<'ctx>>,
    wasm_type_check: OnceCell<FunctionValue<'ctx>>,
    wasm_memory_grow: OnceCell<FunctionValue<'ctx>>,
}

#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum TrapEnum {
    Unknown = 0,
    MemoryOutOfBounds = 1,
    /// `call_indirect` instruction failed
    TableOutOfBounds = 2,
    /// `call_indirect` instruction failed
    IndirectCallToNull = 3,
    /// `call_indirect` instruction failed
    BadSignature = 4,
    /// `unreachable` instruction
    UnreachableCodeReached = 5,
    StackOverflow = 6,
    HeapMisaligned = 7,
    IntegerOverflow = 8,
    IntegerDivisionByZero = 9,
    BadConversionToInteger = 10,
}

#[derive(Debug)]
/// the index of Store struct
struct VMContext<'ctx> {
    memory: Option<AOTMemory>,
    globals: Vec<AOTGlobal>,
    import_funcs: Vec<ImportFunc<'ctx>>,
    tables: Vec<AOTTable>,
    ty: StructType<'ctx>,
    funcref: StructType<'ctx>,
    /// * export: `unsafe extern "C-unwind" fn(*mut VMFuncRef, *mut ValRaw)`
    /// * import: `unsafe extern "C-unwind" fn(*mut VMArrayCallContext, *mut ValRaw)`
    array_call_trampoline_ty: FunctionType<'ctx>,
    array_call_context: StructType<'ctx>,
    force_linkage: Option<Linkage>,
    vmctx_mode: VMContextMode,
    memory_mode: MemoryMode,
    check_divided_by_zero: bool,
    pointer_width: PointerWidth,
}

impl<'ctx> VMContext<'ctx> {
    fn new(ctx: &'ctx LLVMContext, opt: ParsedCodeGenOptions) -> Self {
        let ptr_ty = ctx.i8_type().ptr_type(AddressSpace::default());
        // TODO: set unwind flag?
        // TODO: set align flag?
        let array_call_trampoline_ty = ctx
            .void_type()
            .fn_type(&[ptr_ty.into(), ptr_ty.into()], false);
        VMContext {
            memory: None,
            globals: vec![],
            import_funcs: vec![],
            tables: vec![],
            ty: ctx.opaque_struct_type("Store"),
            funcref: ctx.opaque_struct_type("VMFuncRef"),
            array_call_trampoline_ty,
            array_call_context: ctx.opaque_struct_type("VMArrayCallContext"),
            force_linkage: opt.force_linkage,
            vmctx_mode: opt.vmctx_mode,
            memory_mode: opt.memory_mode,
            check_divided_by_zero: opt.check_divided_by_zero,
            pointer_width: opt.pointer_width,
        }
    }
}

pub struct ModuleContext<'ctx> {
    pub(crate) ctx: &'ctx LLVMContext,
    pub module: Module<'ctx>,
    pub(crate) builder: Builder<'ctx>,
    pub(crate) types: Vec<FuncType>,
    pub(crate) funcs: Vec<FunctionContext<'ctx>>,
    pub(crate) vmctx: VMContext<'ctx>,
    pub(crate) current: usize,
    pub(crate) builtins: Builtin<'ctx>,
}

impl<'a, 'ctx> ModuleContext<'ctx> {
    fn current(&'a self) -> &'a FunctionContext<'ctx> {
        &self.funcs[self.current]
    }

    fn current_mut(&'a mut self) -> &'a mut FunctionContext<'ctx> {
        &mut self.funcs[self.current]
    }

    fn frame(&'a self) -> &'a Vec<FrameValue<'ctx>> {
        &self.current().frames
    }

    fn frame_mut(&'a mut self) -> &'a mut Vec<FrameValue<'ctx>> {
        &mut self.current_mut().frames
    }

    fn frame_pop(&'a mut self) -> Option<FrameValue<'ctx>> {
        self.frame_mut().pop()
    }

    fn frame_push(&'a mut self, val: FrameValue<'ctx>) {
        self.frame_mut().push(val)
    }

    fn get_block_frame(&self, depth: u32) -> Result<&BlockFrameItem<'ctx>> {
        self.current().get_block_frame(depth)
    }

    fn get_block_frame_mut(&'a mut self, depth: u32) -> Result<&'a mut BlockFrameItem<'ctx>> {
        self.current_mut().get_block_frame_mut(depth)
    }

    fn block_depth(&self) -> usize {
        self.current().block_depth()
    }

    pub fn block_is_unreachable(&self, depth: u32) -> Result<bool> {
        self.current().block_is_unreachable(depth)
    }

    pub fn get_block(&self, depth: u32) -> Result<BasicBlock<'ctx>> {
        self.current().get_block(depth)
    }

    pub fn last_block(&self) -> BasicBlock<'ctx> {
        self.current().last_block()
    }

    pub fn last_frame_name(&self) -> &'static str {
        self.current().last_frame_name()
    }

    pub fn last_block_is_unreachable(&self) -> bool {
        self.current().last_block_is_unreachable()
    }

    pub fn append_basic_block(&mut self, depth: u32, block: BasicBlock<'ctx>) {
        self.current_mut().append_basic_block(depth, block)
    }
}

impl<'ctx> ModuleContext<'ctx> {
    fn new(ctx: &'ctx LLVMContext, opt: ParsedCodeGenOptions, module_name: String) -> Self {
        let module = ctx.create_module(&module_name);
        let builder = ctx.create_builder();
        let vmctx = VMContext::new(ctx, opt);
        Self {
            ctx,
            module,
            builder,
            types: vec![],
            funcs: vec![],
            vmctx,
            current: 0,
            builtins: Builtin::default(),
        }
    }

    fn map_wasm_type(&self, wasm_type: ValType) -> BasicTypeEnum<'ctx> {
        use ValType::*;
        match wasm_type {
            I32 => self.ctx.i32_type().into(),
            I64 => self.ctx.i64_type().into(),
            F32 => self.ctx.f32_type().into(),
            F64 => self.ctx.f64_type().into(),
            V128 => todo!("v128"),
            Ref(_) => todo!("ref"),
        }
    }

    fn import_function_linkage(&self, module: &'ctx str) -> Linkage {
        let is_wasi = module == "wasi_snapshot_preview1";
        if let Some(linkage) = self.vmctx.force_linkage {
            return linkage;
        }
        if self.vmctx.vmctx_mode == VMContextMode::FirstParam {
            if is_wasi {
                Linkage::Address
            } else {
                Linkage::FuncRef
            }
        } else {
            if is_wasi {
                Linkage::GOT
            } else {
                Linkage::Address
            }
        }
    }

    /// Used when host call a wasm-call function using array-call.
    /// This function create a trampoline called wa2xatow{index} for type {index} in this module.
    /// the signature is unsafe extern "C-unwind" fn(*mut VMFuncRef, *mut ValRaw)
    /// To call type {index} wasm call function using array call, pass vmfuncref to first param,
    /// and values to second param
    /// set native_call field of VMFuncRef to function you want to call
    /// set type field of VMFuncRef to index
    /// set vmctx field of VMFuncRef to the vmctx of instance
    fn create_array_to_wasm_trampoline(&self, index: usize, ty: &FuncType) -> Result<()> {
        assert_eq!(self.vmctx.vmctx_mode, VMContextMode::FirstParam);

        let func = self.module.add_function(
            &format!("wa2xatow{}", index),
            self.vmctx.array_call_trampoline_ty,
            Some(inkwell::module::Linkage::External),
        );
        utils::set_dso_local(func, true);

        let block = self.ctx.append_basic_block(func, "entry");
        self.builder.position_at_end(block);

        let vm_func_ref = func.get_nth_param(0).unwrap().into_pointer_value();
        let value_array = func.get_nth_param(1).unwrap().into_pointer_value();

        let vmctx_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            vm_func_ref,
            VMFUNCREF_VMCTX,
            &format!("vmctx.ptr"),
        )?;
        let vmctx = self
            .builder
            .build_load(self.ptr_ty(), vmctx_ptr, "vmctx")?
            .into_pointer_value();

        let func_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            vm_func_ref,
            VMFUNCREF_NATIVE_CALL,
            "native_call.ptr",
        )?;
        let native_call = self
            .builder
            .build_load(self.ptr_ty(), func_ptr, "native_call")?
            .into_pointer_value();

        let mut args = Vec::with_capacity(ty.params().len() + 1);
        args.push(vmctx.into());
        let func_ty = self.map_func_ty_to_llvm(ty);
        for (i, param_ty) in func_ty.get_param_types().into_iter().skip(1).enumerate() {
            let value_ptr = unsafe {
                self.builder.build_gep(
                    self.ctx.i64_type(),
                    value_array,
                    &[self.ctx.i32_type().const_int(i as u64, false)],
                    &format!("param{}.ptr", i),
                )?
            };
            let value = self
                .builder
                .build_load(param_ty, value_ptr, &format!("param{}", i))?;
            args.push(value.into());
        }

        let call =
            self.builder
                .build_indirect_call(func_ty, native_call, &args, "trampoline_call")?;
        if !ty.results().is_empty() {
            let val = call.try_as_basic_value().expect_left("non void func");
            // TODO: multi-value
            self.builder.build_store(value_array, val)?;
        }
        self.builder.build_return(None)?;
        Ok(())
    }

    /// Used when wasm call a host defined array-call function using wasm-call
    /// This function create a trampoline called wa2xwtoa{index} for type {index} in this module.
    /// the signature is same as wasm call of type {index}.
    /// To use this trampoline, the import function must have a funcref linkage,
    /// set native_call field of VMFuncRef to this trampoline,
    /// set vmctx field of VMFuncRef to pointer of VMArrayCallContext.
    /// set type_index field of VMFuncRef to index,
    /// and set caller field of VMFuncRef to vmctx of this instance
    /// set trampoline field of VMArrayCallContext to a runtime side trampoline with a signature of
    /// `unsafe extern "C-unwind" fn(*mut VMArrayCallContext, *mut ValRaw)`
    /// set array_call field of VMArrayCallContext to a runtime side function/closure you want to import
    /// set vmctx field of VMArrayCallContext to vmctx of this instance
    /// set type field of VMArrayCallContext to index
    fn create_wasm_to_array_trampoline(&self, index: usize, ty: &FuncType) -> Result<()> {
        assert_eq!(self.vmctx.vmctx_mode, VMContextMode::FirstParam);

        if ty.params().len() > 16 {
            todo!("TODO: length of params > 16");
        }

        let func_ty = self.map_func_ty_to_llvm(ty);
        let func = self.module.add_function(
            &format!("wa2xwtoa{}", index),
            func_ty,
            Some(inkwell::module::Linkage::External),
        );
        utils::set_dso_local(func, true);

        let block = self.ctx.append_basic_block(func, "entry");
        self.builder.position_at_end(block);

        let vmctx = func.get_nth_param(0).unwrap().into_pointer_value();

        let array_size = ty.params().len().max(ty.results().len());
        let value_array = self.builder.build_array_alloca(
            self.ctx.i64_type(),
            self.ctx.i32_type().const_int(array_size as u64, false),
            "params_array",
        )?;

        for (i, param) in func.get_params().into_iter().skip(1).enumerate() {
            let value_ptr = unsafe {
                self.builder.build_gep(
                    self.ctx.i64_type(),
                    value_array,
                    &[self.ctx.i32_type().const_int(i as u64, false)],
                    &format!("param{}.ptr", i),
                )?
            };
            self.builder.build_store(value_ptr, param)?;
        }

        let runtime_trampoline_ptr = self.builder.build_struct_gep(
            self.vmctx.array_call_context,
            vmctx,
            VMARRAY_CALL_CONTEXT_TRAMPOLINE,
            "runtime_trampoline.ptr",
        )?;
        let runtime_trampoline = self
            .builder
            .build_load(self.ptr_ty(), runtime_trampoline_ptr, "runtime_trampoline")?
            .into_pointer_value();

        let args = [vmctx.into(), value_array.into()];
        let call = self.builder.build_indirect_call(
            self.vmctx.array_call_trampoline_ty,
            runtime_trampoline,
            &args,
            "trampoline_call",
        )?;

        if !ty.results().is_empty() {
            let val = self.builder.build_load(
                func_ty.get_return_type().unwrap(),
                value_array,
                "result",
            )?;
            self.builder.build_return(Some(&val))?;
        } else {
            self.builder.build_return(None)?;
        }
        Ok(())
    }

    fn create_import_function(
        &mut self,
        ty_index: usize,
        module: &'ctx str,
        name: &'ctx str,
    ) -> Result<()> {
        let ty = self.types[ty_index].clone();
        let llvm_ty = self.map_func_ty_to_llvm(&ty);
        let linkage = self.import_function_linkage(module);
        let ptr = if linkage == Linkage::GOT {
            self.module.add_function(
                &format!("wa2x.{}.{}", module, name),
                llvm_ty,
                Some(inkwell::module::Linkage::External),
            )
        } else {
            // function body is created in finish_vmctx_setup
            let ptr = self.module.add_function(
                &format!("wa2x.{}.{}.plt", module, name),
                llvm_ty,
                Some(inkwell::module::Linkage::External),
            );
            utils::set_dso_local(ptr, true);
            ptr
        };
        self.vmctx.import_funcs.push(ImportFunc {
            ty,
            linkage,
            index: 0,
            ptr,
            ty_index: ty_index as u32,
        });
        Ok(())
    }

    fn create_memory(&mut self, mem: MemoryType, import: bool) -> Result<()> {
        ensure!(!mem.memory64, "memory64 is not supported");
        ensure!(self.vmctx.memory.is_none(), "multi-memory is not supported");
        let vis = if mem.shared {
            MemoryVisibility::Shared
        } else if import {
            MemoryVisibility::Import
        } else {
            MemoryVisibility::Private
        };
        self.vmctx.memory = Some(AOTMemory {
            memory_base: 0,
            page_num: 0,
            vis,
        });
        Ok(())
    }

    pub(crate) fn create_import_global(&mut self, global: &GlobalType) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change global after setup vmctx"
        );
        if global.mutable {
            self.vmctx.globals.push(AOTGlobal::Mut(MutGlobal {
                index: 0,
                ty: global.content_type,
                indirect: true,
            }));
        } else {
            self.vmctx.globals.push(AOTGlobal::ConstImport(MutGlobal {
                index: 0,
                ty: global.content_type,
                indirect: false,
            }));
        }
        Ok(())
    }

    pub(crate) fn create_global<'module>(&mut self, global: &Global<'module>) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change global after setup vmctx"
        );
        if !global.ty.mutable {
            let op = global.init_expr.get_operators_reader().read()?;
            let ty = global.ty.content_type;
            let val = match op {
                Operator::I32Const { value } if ty == ValType::I32 => Val::I32(value),
                Operator::I64Const { value } if ty == ValType::I64 => Val::I64(value),
                Operator::F32Const { value } if ty == ValType::F32 => {
                    Val::F32(f32::from_bits(value.bits()))
                }
                Operator::F64Const { value } if ty == ValType::F64 => {
                    Val::F64(f64::from_bits(value.bits()))
                }
                Operator::V128Const { value } if ty == ValType::V128 => todo!("v128"),
                Operator::RefNull { hty } => todo!("ref"),
                Operator::RefFunc { function_index } => todo!("ref"),
                _ => bail!("Invalid const expression"),
            };
            self.vmctx.globals.push(AOTGlobal::Const(val))
        } else {
            self.vmctx.globals.push(AOTGlobal::Mut(MutGlobal {
                index: 0, // set in finish_vmctx_setup
                ty: global.ty.content_type,
                indirect: false, // set if export
            }));
        }
        Ok(())
    }

    pub(crate) fn create_import_table<'module>(&mut self, table: &TableType) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change global after setup vmctx"
        );
        ensure!(
            table.element_type == RefType::FUNCREF,
            "only funcref is supported"
        );
        self.vmctx.tables.push(AOTTable {
            index: 0,
            len_ptr: 0,
            indirect: true,
            initial: table.initial,
        });
        Ok(())
    }

    pub(crate) fn create_table<'module>(&mut self, table: &Table<'module>) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change global after setup vmctx"
        );
        ensure!(
            table.ty.element_type == RefType::FUNCREF,
            "only funcref is supported"
        );
        let resizable = table.ty.maximum != Some(table.ty.initial);
        self.vmctx.tables.push(AOTTable {
            index: 0,
            len_ptr: 0,
            indirect: resizable,
            initial: table.ty.initial,
        });
        Ok(())
    }

    pub fn setup_export<'module>(&mut self, export: &Export<'module>) -> Result<()> {
        let index = export.index as usize;
        match export.kind {
            ExternalKind::Func => {
                // FIXME: this is possible
                ensure!(
                    index >= self.vmctx.import_funcs.len(),
                    "Can't export import function"
                );
                let index = index - self.vmctx.import_funcs.len();
                ensure!(
                    index < self.funcs.len(),
                    "export function index out of bound"
                );
            }
            ExternalKind::Memory => {
                ensure!(index == 0, "multi-memory is not supported");
                ensure!(self.vmctx.memory.is_some(), "memory is not exist");
                // memory is alaways export, don't set to indirect
            }
            ExternalKind::Global => {
                ensure!(
                    index < self.vmctx.globals.len(),
                    "export global index out of bound"
                );
                if let AOTGlobal::Mut(global) = &mut self.vmctx.globals[index] {
                    global.indirect = true;
                }
            }
            ExternalKind::Table => {
                ensure!(
                    index < self.vmctx.tables.len(),
                    "export table index out of bound"
                );
                self.vmctx.tables[index].indirect = true;
            }
            _ => bail!("Tag is not supported"),
        }
        Ok(())
    }

    fn ptr_ty(&self) -> PointerType<'ctx> {
        self.ctx.i8_type().ptr_type(AddressSpace::default())
    }

    pub fn finish_vmctx_setup(&mut self) -> Result<()> {
        ensure!(self.vmctx.ty.is_opaque(), "can't setup vmctx again");
        let i64_ty = self.ctx.i64_type();
        let i32_ty = self.ctx.i32_type();
        let ptr_ty = self.ptr_ty();

        struct StructTypeBuilder<'ctx> {
            types: Vec<BasicTypeEnum<'ctx>>,
        }
        impl<'ctx> StructTypeBuilder<'ctx> {
            fn add(&mut self, ty: BasicTypeEnum<'ctx>) -> u32 {
                let now = self.types.len();
                self.types.push(ty);
                now.try_into().unwrap()
            }
        }

        // keep sync with VMFuncRef
        self.vmctx.funcref.set_body(
            &[ptr_ty.into(), ptr_ty.into(), i32_ty.into(), ptr_ty.into()],
            false,
        );
        // keep sync with VMArrayCallContext
        self.vmctx
            .array_call_context
            .set_body(&[ptr_ty.into(), ptr_ty.into(), i32_ty.into()], false);

        let mut builder = StructTypeBuilder { types: vec![] };
        if let Some(mem) = &mut self.vmctx.memory {
            mem.memory_base = if self.vmctx.memory_mode != MemoryMode::SoftMMU {
                builder.add(ptr_ty.into())
            } else {
                u32::MAX // filled later
            };
            mem.page_num = match mem.vis {
                MemoryVisibility::Private => builder.add(i32_ty.into()),
                _ => builder.add(ptr_ty.into()),
            };
        } else {
            eprintln!("warning: memory is not exsit");
        };
        let mut globals = std::mem::take(&mut self.vmctx.globals);
        for g in &mut globals {
            match g {
                AOTGlobal::Mut(global) => {
                    global.index = if global.indirect {
                        builder.add(ptr_ty.into())
                    } else {
                        builder.add(self.map_wasm_type(global.ty))
                    };
                }
                AOTGlobal::Const(val) => {}
                AOTGlobal::ConstImport(global) => {
                    global.index = builder.add(self.map_wasm_type(global.ty));
                }
            }
        }
        self.vmctx.globals = globals;
        for impfunc in &mut self.vmctx.import_funcs {
            match impfunc.linkage {
                Linkage::GOT => {}
                Linkage::Address => impfunc.index = builder.add(ptr_ty.into()),
                Linkage::FuncRef => impfunc.index = builder.add(self.vmctx.funcref.into()),
            }
        }
        for table in &mut self.vmctx.tables {
            if table.indirect {
                table.index = builder.add(ptr_ty.into());
                table.len_ptr = builder.add(ptr_ty.into());
            } else {
                table.index = builder.add(self.vmctx.funcref.array_type(table.initial).into());
                table.len_ptr = u32::MAX;
            }
        }
        if self.vmctx.memory_mode == MemoryMode::SoftMMU {
            if let Some(mem) = &mut self.vmctx.memory {
                mem.memory_base = builder.add(ptr_ty.into()); // FIXME: which type?
            }
        }
        let types = builder.types;
        self.vmctx.ty.set_body(&types, false);
        for (idx, impfunc) in self.vmctx.import_funcs.iter().enumerate() {
            match impfunc.linkage {
                Linkage::GOT => {}
                Linkage::Address => self.create_import_func_plt(impfunc, idx)?,
                Linkage::FuncRef => self.create_import_funcref_plt(impfunc, idx)?,
            }
        }
        Ok(())
    }

    fn create_import_func_plt(&self, impfunc: &ImportFunc<'ctx>, idx: usize) -> Result<()> {
        let basic_block = self.ctx.append_basic_block(impfunc.ptr, "entry");
        self.builder.position_at_end(basic_block);

        let current_vmctx = match self.vmctx.vmctx_mode {
            VMContextMode::FirstParam => impfunc
                .ptr
                .get_first_param()
                .context("first param")?
                .into_pointer_value(),
            VMContextMode::GlobalPointer => {
                todo!("get gp")
            }
            VMContextMode::ThreadLocal => {
                todo!("get tp")
            }
        };

        let address_ptr = self.build_get_vmctx(
            current_vmctx,
            impfunc.index,
            &format!("import_func{}_address.ptr", idx),
        )?;
        let address = self
            .builder
            .build_load(
                self.ptr_ty(),
                address_ptr,
                &format!("import_func{}_address", idx),
            )?
            .into_pointer_value();
        let ty = &impfunc.ty;
        let args: Vec<_> = impfunc
            .ptr
            .get_params()
            .into_iter()
            .map(|b| b.into())
            .collect();

        let val =
            self.builder
                .build_indirect_call(impfunc.ptr.get_type(), address, &args, "call")?;

        if !ty.results().is_empty() {
            let val = val.try_as_basic_value().expect_left("non void func");
            self.builder.build_return(Some(&val))?;
        } else {
            self.builder.build_return(None)?;
        }
        Ok(())
    }

    fn create_import_funcref_plt(&self, impfunc: &ImportFunc<'ctx>, idx: usize) -> Result<()> {
        let basic_block = self.ctx.append_basic_block(impfunc.ptr, "entry");
        self.builder.position_at_end(basic_block);

        let current_vmctx = match self.vmctx.vmctx_mode {
            VMContextMode::FirstParam => impfunc
                .ptr
                .get_first_param()
                .context("first param")?
                .into_pointer_value(),
            VMContextMode::GlobalPointer => {
                todo!("get gp")
            }
            VMContextMode::ThreadLocal => {
                todo!("get tp")
            }
        };
        let vm_func_ref = self.build_get_vmctx(
            current_vmctx,
            impfunc.index,
            &format!("import_func{}_vm_func_ref.ptr", idx),
        )?;
        let vmctx_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            vm_func_ref,
            VMFUNCREF_VMCTX,
            &format!("import_func{}_vmctx.ptr", idx),
        )?;
        let vmctx = self
            .builder
            .build_load(
                self.ptr_ty(),
                vmctx_ptr,
                &format!("import_func{}_vmctx", idx),
            )?
            .into_pointer_value();

        let func_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            vm_func_ref,
            VMFUNCREF_NATIVE_CALL,
            &format!("import_func{}_native_call.ptr", idx),
        )?;
        let native_call = self
            .builder
            .build_load(
                self.ptr_ty(),
                func_ptr,
                &format!("import_func{}_native_call", idx),
            )?
            .into_pointer_value();

        let ty = &impfunc.ty;
        let mut args: Vec<_> = impfunc
            .ptr
            .get_params()
            .into_iter()
            .map(|b| b.into())
            .collect();

        match self.vmctx.vmctx_mode {
            VMContextMode::FirstParam => args[0] = vmctx.into(),
            VMContextMode::GlobalPointer => {
                todo!("switch gp")
            }
            VMContextMode::ThreadLocal => {
                todo!("switch tp")
            }
        }
        let val =
            self.builder
                .build_indirect_call(impfunc.ptr.get_type(), native_call, &args, "call")?;
        match self.vmctx.vmctx_mode {
            VMContextMode::FirstParam => {}
            VMContextMode::GlobalPointer => {
                todo!("switch back gp")
            }
            VMContextMode::ThreadLocal => {
                todo!("switch back tp")
            }
        }
        if !ty.results().is_empty() {
            let val = val.try_as_basic_value().expect_left("non void func");
            self.builder.build_return(Some(&val))?;
        } else {
            self.builder.build_return(None)?;
        }
        Ok(())
    }

    fn get_current_vmctx_ptr(&self) -> Result<PointerValue<'ctx>> {
        match self.vmctx.vmctx_mode {
            VMContextMode::FirstParam => Ok(self
                .current()
                .ptr
                .get_first_param()
                .context("first param")?
                .into_pointer_value()),
            _ => todo!("vmctx mode"),
        }
    }

    fn build_get_vmctx(
        &self,
        ptr: PointerValue<'ctx>,
        index: u32,
        name: &str,
    ) -> Result<PointerValue<'ctx>> {
        let vmctx_type = self.vmctx.ty;
        self.builder
            .build_struct_gep(vmctx_type, ptr, index, name)
            .map_err(|_| anyhow!("get_vmctx index out of bound"))
    }

    fn build_get_current_vmctx(&self, index: u32, name: &str) -> Result<PointerValue<'ctx>> {
        let vmctx_ptr = self.get_current_vmctx_ptr()?;
        self.build_get_vmctx(vmctx_ptr, index, name)
    }

    fn get_memory_base(&mut self) -> Result<PointerValue<'ctx>> {
        // set in compile_function
        if let Some(p) = self.current().memory_base.get() {
            return Ok(*p);
        }
        bail!("memory_base is missing")
    }

    fn map_func_ty_to_llvm(&self, ty: &FuncType) -> FunctionType<'ctx> {
        use wasmparser::ValType::*;
        let mut params = vec![];
        if self.vmctx.vmctx_mode == VMContextMode::FirstParam {
            params.push(self.ptr_ty().into())
        }
        params.extend(
            ty.params()
                .into_iter()
                .map(|t| BasicMetadataTypeEnum::from(self.map_wasm_type(*t))),
        );
        match ty.results().len() {
            0 => self.ctx.void_type().fn_type(&params, false),
            1 => match ty.results()[0] {
                I32 => self.ctx.i32_type().fn_type(&params, false),
                I64 => self.ctx.i64_type().fn_type(&params, false),
                F32 => self.ctx.f32_type().fn_type(&params, false),
                F64 => self.ctx.f64_type().fn_type(&params, false),
                _ => todo!("ref or v128"),
            },
            _ => todo!("multi-value"),
        }
    }

    fn create_next_function(&mut self, ty: u32) -> Result<()> {
        let ty = self.types[ty as usize].clone();
        let func_ty = self.map_func_ty_to_llvm(&ty);
        let ptr = self.module.add_function(
            &format!("func{}", self.funcs.len() + self.vmctx.import_funcs.len()),
            func_ty,
            Some(inkwell::module::Linkage::External),
        );
        utils::set_dso_local(ptr, true);
        let block = self.ctx.append_basic_block(ptr, "entry");
        let func_ctx = FunctionContext::new(block, ty.clone(), ptr);
        self.funcs.push(func_ctx);
        Ok(())
    }

    fn compile_function(
        &mut self,
        locals: LocalsReader<'ctx>,
        mut ops: OperatorsReader<'ctx>,
    ) -> Result<()> {
        let block = self.last_block();
        self.builder.position_at_end(block);

        for (i, param) in self
            .current()
            .ptr
            .get_params()
            .into_iter()
            .skip((self.vmctx.vmctx_mode == VMContextMode::FirstParam) as usize)
            .enumerate()
        {
            let local_var = self
                .builder
                .build_alloca(param.get_type(), &format!("local_{i}"))?;
            self.builder.build_store(local_var, param)?;
            let ty = self.current().ty.params()[i];
            self.current_mut().locals.push((local_var, ty))
        }
        let mut i = self.current().ptr.count_params() as usize
            - (self.vmctx.vmctx_mode == VMContextMode::FirstParam) as usize;
        for l in locals.into_iter() {
            let (count, local_ty) = l?;
            for j in 0..(count as usize) {
                let i = i + j;
                let local_llty = self.map_wasm_type(local_ty);
                let local_var = self
                    .builder
                    .build_alloca(local_llty, &format!("local_{i}"))?;
                self.builder
                    .build_store(local_var, local_llty.const_zero())?;
                self.current_mut().locals.push((local_var, local_ty))
            }
            i += count as usize;
        }
        if let Some(mem) = &self.vmctx.memory {
            if self.vmctx.memory_mode != MemoryMode::SoftMMU {
                let mem_base_ptr =
                    self.build_get_current_vmctx(mem.memory_base, "memory_base_ptr")?;
                let val = self
                    .builder
                    .build_load(self.ptr_ty(), mem_base_ptr, "memory_base")?
                    .into_pointer_value();
                self.current_mut().memory_base.set(val).unwrap();
            } else {
                let mem_base_ptr =
                    self.build_get_current_vmctx(mem.memory_base, "memory_base_ptr")?;
                self.current_mut().memory_base.set(mem_base_ptr).unwrap();
            }
        }
        while !ops.eof() {
            ops.visit_operator(self)??;
        }
        self.current += 1;
        Ok(())
    }

    pub(crate) fn build_trap(&mut self, val: TrapEnum) -> Result<()> {
        let trap = *self.builtins.wasm_trap.get_or_init(|| {
            let ty = self
                .ctx
                .void_type()
                .fn_type(&[self.ptr_ty().into(), self.ctx.i32_type().into()], false);
            let val =
                self.module
                    .add_function("wa2x_trap", ty, Some(inkwell::module::Linkage::External));
            let noreturn = Attribute::get_named_enum_kind_id("noreturn");
            let noreturn = self.ctx.create_enum_attribute(noreturn, 1);
            val.add_attribute(AttributeLoc::Function, noreturn);
            val
        });
        self.builder.build_call(
            trap,
            &[
                self.get_current_vmctx_ptr()?.into(),
                self.ctx.i32_type().const_int(val as u64, false).into(),
            ],
            "",
        )?;
        self.builder.build_unreachable()?;
        Ok(())
    }

    pub(crate) fn build_return(&self) -> Result<()> {
        if self.current().ty.results().len() == 0 {
            self.builder.build_return(None)?;
        } else {
            let results_ty = self.current().ty.results();
            if results_ty.len() > 1 {
                todo!("unimplemented: multi value")
            }
            let val = self.frame().last().context("return")?.clone().into_val();
            self.builder.build_return(Some(&val))?;
        }
        Ok(())
    }

    pub(crate) fn basic_value_to_frame(
        val: BasicValueEnum<'ctx>,
        ty: ValType,
    ) -> Result<FrameValue<'ctx>> {
        let val = match val {
            BasicValueEnum::IntValue(int) if ty == ValType::I32 => FrameValue::I32(int),
            BasicValueEnum::IntValue(int) if ty == ValType::I64 => FrameValue::I64(int),
            BasicValueEnum::FloatValue(float) if ty == ValType::F32 => FrameValue::F32(float),
            BasicValueEnum::FloatValue(float) if ty == ValType::F64 => FrameValue::F64(float),
            _ => todo!("ref or v128"),
        };
        Ok(val)
    }

    pub(crate) fn get_local_ty(&mut self, index: u32) -> Result<(PointerValue<'ctx>, ValType)> {
        Ok(self
            .current_mut()
            .locals
            .get_mut(index as usize)
            .context("get_local")?
            .to_owned())
    }

    pub(crate) fn get_local(&mut self, index: u32, ty: ValType) -> Result<PointerValue<'ctx>> {
        let (local, local_ty) = self.get_local_ty(index)?;
        ensure!(ty == local_ty, "mismatch type");
        Ok(local)
    }

    pub(crate) fn enter_block(
        &mut self,
        mut inst: BlockInstType<'ctx>,
        ty: FuncType,
    ) -> Result<()> {
        let current_depth = self.block_depth();
        let this_name = format!("b{}{}", current_depth, inst);
        let this_block = self
            .ctx
            .insert_basic_block_after(self.last_block(), &this_name);
        let mut after = this_block;
        match &mut inst {
            BlockInstType::If { else_block, .. } => {
                let else_name = format!("b{}else", current_depth);
                let new_block = self.ctx.insert_basic_block_after(this_block, &else_name);
                after = new_block;
                *else_block = new_block;
            }
            BlockInstType::Loop { label, .. } => *label = this_block,
            _ => {}
        }
        let then_name = format!(
            "b{}{}_after_{}",
            current_depth - 1,
            self.last_frame_name(),
            inst
        );
        let then_block = self.ctx.insert_basic_block_after(after, &then_name);
        self.current_mut()
            .enter_block(inst, ty, this_block, then_block);
        Ok(())
    }

    pub(crate) fn br_add_phi_incoming(
        &self,
        phi: &[PhiValue],
        ty: &[ValType],
        incoming_block: BasicBlock<'ctx>,
    ) -> Result<()> {
        ensure!(phi.len() == ty.len(), "frame type mismatch");
        let frame_base = self.frame().len() - ty.len();
        for i in 0..ty.len() {
            ensure!(
                ty[i] == self.frame()[frame_base + i].ty(),
                "frame type mismatch"
            );
            let val = self.frame()[frame_base + i].clone().into_val();
            phi[i].add_incoming(&[(&val, incoming_block)])
        }
        Ok(())
    }

    pub(crate) fn add_br_target_and_get_block(&self, relative_depth: u32) -> Result<BasicBlock> {
        self.add_br_table_target(relative_depth)?;
        match &self.get_block_frame(relative_depth)?.inst {
            BlockInstType::Func => {
                let current_block = self.last_block();
                let return_block = self.ctx.insert_basic_block_after(current_block, "b0func");
                self.builder.position_at_end(return_block);
                self.build_return()?;
                self.builder.position_at_end(current_block);
                Ok(return_block)
            }
            BlockInstType::Block { result }
            | BlockInstType::Else { result }
            | BlockInstType::If { result, .. } => self.get_block(relative_depth + 1),
            BlockInstType::Loop { label, .. } => Ok(*label),
        }
    }

    pub(crate) fn add_br_table_target(&self, relative_depth: u32) -> Result<()> {
        if self.last_block_is_unreachable() {
            return Ok(());
        }
        let target_block = match &self.get_block_frame(relative_depth)?.inst {
            BlockInstType::Func => {}
            BlockInstType::Block { result }
            | BlockInstType::Else { result }
            | BlockInstType::If { result, .. } => {
                let incoming_block = self.last_block();
                let ty = self.current().get_block_frame_ty(relative_depth)?;
                self.br_add_phi_incoming(&result, ty.results(), incoming_block)?;
            }
            BlockInstType::Loop { params, .. } => {
                let incoming_block = self.last_block();
                let ty = self.current().get_block_frame_ty(relative_depth)?;
                self.br_add_phi_incoming(&params, ty.params(), incoming_block)?;
            }
        };
        Ok(())
    }

    pub(crate) fn create_unreachable_block(&mut self) -> Result<()> {
        let current_block = self.last_block();
        let tmp_block = self
            .ctx
            .insert_basic_block_after(current_block, "unreachable_block");
        self.builder.position_at_end(tmp_block);
        self.current_mut().append_unreachable_block(tmp_block);
        Ok(())
    }

    pub(crate) fn block_to_func_ty(&self, blockty: BlockType) -> FuncType {
        match blockty {
            BlockType::Empty => FuncType::new([], []),
            BlockType::Type(t) => FuncType::new([], [t]),
            BlockType::FuncType(f) => self.types[f as usize].clone(),
        }
    }

    pub(crate) fn get_memory_page_num(&mut self) -> Result<IntValue<'ctx>> {
        if let Some(mem) = &self.vmctx.memory {
            let mut ptr = self.build_get_current_vmctx(mem.page_num, "page_num_ptr")?;
            if mem.vis != MemoryVisibility::Private {
                ptr = self
                    .builder
                    .build_load(self.ptr_ty(), ptr, "page_num_export_ptr")?
                    .into_pointer_value();
            }
            let val = self
                .builder
                .build_load(self.ctx.i32_type(), ptr, "page_num")?
                .into_int_value();
            if mem.vis == MemoryVisibility::Shared {
                let inst = self
                    .last_block()
                    .get_last_instruction()
                    .context("last inst")?;
                inst.set_alignment(4).unwrap();
                inst.set_atomic_ordering(inkwell::AtomicOrdering::Acquire)
                    .unwrap();
            }
            Ok(val)
        } else {
            bail!("memory is not exsit")
        }
    }

    /// this return a 64bit memory size
    pub(crate) fn get_memory_size64(&mut self) -> Result<IntValue<'ctx>> {
        let page_num = self.get_memory_page_num()?;
        let page_shift = self.ctx.i32_type().const_int(16, false);
        let memory_size = self
            .builder
            .build_left_shift(page_num, page_shift, "memory_size")?;
        let memory_size_64 =
            self.builder
                .build_int_z_extend(memory_size, self.ctx.i64_type(), "memory_size_64")?;
        Ok(memory_size_64)
    }

    pub(crate) fn get_memory_ptr(
        &mut self,
        memarg: &MemArg,
        size: u32,
        name: &str,
    ) -> Result<PointerValue<'ctx>> {
        ensure!(memarg.memory == 0, "don't support multi-memory");
        let base = self.get_memory_base()?;
        let offset = self.frame_pop().context("get memory offset")?.get_i32()?;
        let mut offset64 =
            self.builder
                .build_int_z_extend(offset, self.ctx.i64_type(), "addr_base")?;
        if memarg.offset != 0 {
            // https://github.com/WebAssembly/spec/issues/648
            // memarg.offset is added as unsigned 64bit integer on 64bit system
            let rhs = self.ctx.i64_type().const_int(memarg.offset, false);
            offset64 = self.builder.build_int_add(offset64, rhs, "addr_offset")?;
        }
        if self.vmctx.memory_mode == MemoryMode::Branch {
            let memory_size = self.get_memory_size64()?;
            let access_size = self.ctx.i64_type().const_int(size as u64, false);
            let offset_end =
                self.builder
                    .build_int_add(offset64, access_size, "addr_offset_end")?;
            let outofbound = self.builder.build_int_compare(
                IntPredicate::UGT,
                offset_end,
                memory_size,
                "memory_outofbound",
            )?;
            self.trap_if(outofbound, TrapEnum::MemoryOutOfBounds)?;
        }
        let val = unsafe {
            self.builder
                .build_gep(self.ctx.i8_type(), base, &[offset64], name)?
        };
        Ok(val)
    }

    pub(crate) fn build_i32_binop(&mut self, name: &'static str, op: IntPredicate) -> Result<()> {
        let rhs = self.frame_pop().context(name)?.get_i32()?;
        let lhs = self.frame_pop().context(name)?.get_i32()?;
        let val = self.builder.build_int_compare(op, lhs, rhs, name)?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    pub(crate) fn build_i64_binop(&mut self, name: &'static str, op: IntPredicate) -> Result<()> {
        let rhs = self.frame_pop().context(name)?.get_i64()?;
        let lhs = self.frame_pop().context(name)?.get_i64()?;
        let val = self.builder.build_int_compare(op, lhs, rhs, name)?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    pub(crate) fn build_f32_binop(&mut self, name: &'static str, op: FloatPredicate) -> Result<()> {
        let rhs = self.frame_pop().context(name)?.get_f32()?;
        let lhs = self.frame_pop().context(name)?.get_f32()?;
        let val = self.builder.build_float_compare(op, lhs, rhs, name)?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    pub(crate) fn build_f64_binop(&mut self, name: &'static str, op: FloatPredicate) -> Result<()> {
        let rhs = self.frame_pop().context(name)?.get_f64()?;
        let lhs = self.frame_pop().context(name)?.get_f64()?;
        let val = self.builder.build_float_compare(op, lhs, rhs, name)?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    pub(crate) fn get_wasm_type_check(&mut self) -> FunctionValue<'ctx> {
        // fn wa2x_type_check(vmctx: *const VMContext, type_index: i32, func: *const FuncRef)
        *self.builtins.wasm_type_check.get_or_init(|| {
            let ty = self.ctx.void_type().fn_type(
                &[
                    self.ptr_ty().into(),
                    self.ctx.i32_type().into(),
                    self.ptr_ty().into(),
                ],
                false,
            );
            self.module.add_function(
                "wa2x_type_check",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        })
    }

    pub(crate) fn get_wasm_memory_grow(&mut self) -> FunctionValue<'ctx> {
        *self.builtins.wasm_memory_grow.get_or_init(|| {
            let ret = self.ctx.i32_type();
            let ty = ret.fn_type(&[self.ptr_ty().into(), self.ctx.i32_type().into()], false);
            self.module.add_function(
                "wa2x_memory_grow",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        })
    }

    pub(crate) fn get_i32_to_i1(&mut self) -> Result<IntValue<'ctx>> {
        let val = self.frame_pop().context("i32 to i1")?.get_i32()?;
        if val.get_type().get_bit_width() == 1 {
            Ok(val)
        } else {
            let val = self.builder.build_int_compare(
                IntPredicate::NE,
                self.ctx.i32_type().const_zero(),
                val,
                "i32toi1",
            )?;
            Ok(val)
        }
    }

    // TODO: set unlikely attribute to trap branch
    fn trap_if(&mut self, val: IntValue<'ctx>, reason: TrapEnum) -> Result<()> {
        let fail_block = self
            .ctx
            .insert_basic_block_after(self.last_block(), "check_fail");
        let this_name = format!("b{}{}", self.block_depth(), self.last_frame_name());
        let then_block = self.ctx.insert_basic_block_after(fail_block, &this_name);
        self.builder
            .build_conditional_branch(val, fail_block, then_block)?;
        self.builder.position_at_end(fail_block);
        self.build_trap(reason)?;
        self.builder.position_at_end(then_block);
        self.append_basic_block(0, then_block);
        Ok(())
    }
}

macro_rules! ignore_unreachable_code {
    ($self: expr) => {
        if $self.last_block_is_unreachable() {
            return Ok(());
        }
    };
}

macro_rules! visit_proposal_threads_self {
    ($op:ident) => {
        fn $op(&mut self) -> Self::Output {
            todo!(
                "unimplemented phase 3 proposal: threads. op: {}",
                stringify!($op)
            )
        }
    };
}
macro_rules! visit_proposal_threads_memarg {
    ($op:ident) => {
        fn $op(&mut self, memarg: MemArg) -> Self::Output {
            todo!(
                "unimplemented phase 3 proposal: threads. op: {}",
                stringify!($op)
            )
        }
    };
}
macro_rules! visit_proposal_threads {
    () => {
        visit_proposal_threads_memarg!(visit_memory_atomic_notify);
        visit_proposal_threads_memarg!(visit_memory_atomic_wait32);
        visit_proposal_threads_memarg!(visit_memory_atomic_wait64);
        visit_proposal_threads_self!(visit_atomic_fence);
        visit_proposal_threads_memarg!(visit_i32_atomic_load);
        visit_proposal_threads_memarg!(visit_i64_atomic_load);
        visit_proposal_threads_memarg!(visit_i32_atomic_load8_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_load16_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_load8_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_load16_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_load32_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_store);
        visit_proposal_threads_memarg!(visit_i64_atomic_store);
        visit_proposal_threads_memarg!(visit_i32_atomic_store8);
        visit_proposal_threads_memarg!(visit_i32_atomic_store16);
        visit_proposal_threads_memarg!(visit_i64_atomic_store8);
        visit_proposal_threads_memarg!(visit_i64_atomic_store16);
        visit_proposal_threads_memarg!(visit_i64_atomic_store32);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_add);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_add);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_add_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_add_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_add_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_add_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_add_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_sub);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_sub);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_sub_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_sub_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_sub_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_sub_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_sub_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_and);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_and);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_and_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_and_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_and_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_and_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_and_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_or);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_or);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_or_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_or_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_or_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_or_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_or_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_xor);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_xor);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_xor_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_xor_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_xor_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_xor_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_xor_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_xchg);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_xchg);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_xchg_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_xchg_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_xchg_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_xchg_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_xchg_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw_cmpxchg);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw_cmpxchg);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw8_cmpxchg_u);
        visit_proposal_threads_memarg!(visit_i32_atomic_rmw16_cmpxchg_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw8_cmpxchg_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw16_cmpxchg_u);
        visit_proposal_threads_memarg!(visit_i64_atomic_rmw32_cmpxchg_u);
    };
}
macro_rules! visit_simd_self {
    ($op:ident) => {
        fn $op(&mut self) -> Self::Output {
            todo!(
                "unimplemented wasm 2.0 features: simd. op: {}",
                stringify!($op)
            )
        }
    };
}
macro_rules! visit_simd_memarg {
    ($op:ident) => {
        fn $op(&mut self, memarg: MemArg) -> Self::Output {
            todo!(
                "unimplemented wasm 2.0 features: simd. op: {}",
                stringify!($op)
            )
        }
    };
}
macro_rules! visit_simd_memarg_lane {
    ($op:ident) => {
        fn $op(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
            todo!(
                "unimplemented wasm 2.0 features: simd. op: {}",
                stringify!($op)
            )
        }
    };
}
macro_rules! visit_simd_lane {
    ($op:ident) => {
        fn $op(&mut self, lane: u8) -> Self::Output {
            todo!(
                "unimplemented wasm 2.0 features: simd. op: {}",
                stringify!($op)
            )
        }
    };
}
macro_rules! visit_simd {
    () => {
        visit_simd_memarg!(visit_v128_load);
        visit_simd_memarg!(visit_v128_load8x8_s);
        visit_simd_memarg!(visit_v128_load8x8_u);
        visit_simd_memarg!(visit_v128_load16x4_s);
        visit_simd_memarg!(visit_v128_load16x4_u);
        visit_simd_memarg!(visit_v128_load32x2_s);
        visit_simd_memarg!(visit_v128_load32x2_u);
        visit_simd_memarg!(visit_v128_load8_splat);
        visit_simd_memarg!(visit_v128_load16_splat);
        visit_simd_memarg!(visit_v128_load32_splat);
        visit_simd_memarg!(visit_v128_load64_splat);
        visit_simd_memarg!(visit_v128_load32_zero);
        visit_simd_memarg!(visit_v128_load64_zero);
        visit_simd_memarg!(visit_v128_store);
        visit_simd_memarg_lane!(visit_v128_load8_lane);
        visit_simd_memarg_lane!(visit_v128_load16_lane);
        visit_simd_memarg_lane!(visit_v128_load32_lane);
        visit_simd_memarg_lane!(visit_v128_load64_lane);
        visit_simd_memarg_lane!(visit_v128_store8_lane);
        visit_simd_memarg_lane!(visit_v128_store16_lane);
        visit_simd_memarg_lane!(visit_v128_store32_lane);
        visit_simd_memarg_lane!(visit_v128_store64_lane);
        fn visit_v128_const(&mut self, value: V128) -> Self::Output {
            todo!("unimplemented wasm 2.0 features: simd. op: v128.const")
        }

        fn visit_i8x16_shuffle(&mut self, lanes: [u8; 16]) -> Self::Output {
            todo!("unimplemented wasm 2.0 proposal: simd. op: i8x16.shuffle")
        }
        visit_simd_lane!(visit_i8x16_extract_lane_s);
        visit_simd_lane!(visit_i8x16_extract_lane_u);
        visit_simd_lane!(visit_i8x16_replace_lane);
        visit_simd_lane!(visit_i16x8_extract_lane_s);
        visit_simd_lane!(visit_i16x8_extract_lane_u);
        visit_simd_lane!(visit_i16x8_replace_lane);
        visit_simd_lane!(visit_i32x4_extract_lane);
        visit_simd_lane!(visit_i32x4_replace_lane);
        visit_simd_lane!(visit_i64x2_extract_lane);
        visit_simd_lane!(visit_i64x2_replace_lane);
        visit_simd_lane!(visit_f32x4_extract_lane);
        visit_simd_lane!(visit_f32x4_replace_lane);
        visit_simd_lane!(visit_f64x2_extract_lane);
        visit_simd_lane!(visit_f64x2_replace_lane);
        visit_simd_self!(visit_i8x16_swizzle);
        visit_simd_self!(visit_i8x16_splat);
        visit_simd_self!(visit_i16x8_splat);
        visit_simd_self!(visit_i32x4_splat);
        visit_simd_self!(visit_i64x2_splat);
        visit_simd_self!(visit_f32x4_splat);
        visit_simd_self!(visit_f64x2_splat);
        visit_simd_self!(visit_i8x16_eq);
        visit_simd_self!(visit_i8x16_ne);
        visit_simd_self!(visit_i8x16_lt_s);
        visit_simd_self!(visit_i8x16_lt_u);
        visit_simd_self!(visit_i8x16_gt_s);
        visit_simd_self!(visit_i8x16_gt_u);
        visit_simd_self!(visit_i8x16_le_s);
        visit_simd_self!(visit_i8x16_le_u);
        visit_simd_self!(visit_i8x16_ge_s);
        visit_simd_self!(visit_i8x16_ge_u);
        visit_simd_self!(visit_i16x8_eq);
        visit_simd_self!(visit_i16x8_ne);
        visit_simd_self!(visit_i16x8_lt_s);
        visit_simd_self!(visit_i16x8_lt_u);
        visit_simd_self!(visit_i16x8_gt_s);
        visit_simd_self!(visit_i16x8_gt_u);
        visit_simd_self!(visit_i16x8_le_s);
        visit_simd_self!(visit_i16x8_le_u);
        visit_simd_self!(visit_i16x8_ge_s);
        visit_simd_self!(visit_i16x8_ge_u);
        visit_simd_self!(visit_i32x4_eq);
        visit_simd_self!(visit_i32x4_ne);
        visit_simd_self!(visit_i32x4_lt_s);
        visit_simd_self!(visit_i32x4_lt_u);
        visit_simd_self!(visit_i32x4_gt_s);
        visit_simd_self!(visit_i32x4_gt_u);
        visit_simd_self!(visit_i32x4_le_s);
        visit_simd_self!(visit_i32x4_le_u);
        visit_simd_self!(visit_i32x4_ge_s);
        visit_simd_self!(visit_i32x4_ge_u);
        visit_simd_self!(visit_i64x2_eq);
        visit_simd_self!(visit_i64x2_ne);
        visit_simd_self!(visit_i64x2_lt_s);
        visit_simd_self!(visit_i64x2_gt_s);
        visit_simd_self!(visit_i64x2_le_s);
        visit_simd_self!(visit_i64x2_ge_s);
        visit_simd_self!(visit_f32x4_eq);
        visit_simd_self!(visit_f32x4_ne);
        visit_simd_self!(visit_f32x4_lt);
        visit_simd_self!(visit_f32x4_gt);
        visit_simd_self!(visit_f32x4_le);
        visit_simd_self!(visit_f32x4_ge);
        visit_simd_self!(visit_f64x2_eq);
        visit_simd_self!(visit_f64x2_ne);
        visit_simd_self!(visit_f64x2_lt);
        visit_simd_self!(visit_f64x2_gt);
        visit_simd_self!(visit_f64x2_le);
        visit_simd_self!(visit_f64x2_ge);
        visit_simd_self!(visit_v128_not);
        visit_simd_self!(visit_v128_and);
        visit_simd_self!(visit_v128_andnot);
        visit_simd_self!(visit_v128_or);
        visit_simd_self!(visit_v128_xor);
        visit_simd_self!(visit_v128_bitselect);
        visit_simd_self!(visit_v128_any_true);
        visit_simd_self!(visit_i8x16_abs);
        visit_simd_self!(visit_i8x16_neg);
        visit_simd_self!(visit_i8x16_popcnt);
        visit_simd_self!(visit_i8x16_all_true);
        visit_simd_self!(visit_i8x16_bitmask);
        visit_simd_self!(visit_i8x16_narrow_i16x8_s);
        visit_simd_self!(visit_i8x16_narrow_i16x8_u);
        visit_simd_self!(visit_i8x16_shl);
        visit_simd_self!(visit_i8x16_shr_s);
        visit_simd_self!(visit_i8x16_shr_u);
        visit_simd_self!(visit_i8x16_add);
        visit_simd_self!(visit_i8x16_add_sat_s);
        visit_simd_self!(visit_i8x16_add_sat_u);
        visit_simd_self!(visit_i8x16_sub);
        visit_simd_self!(visit_i8x16_sub_sat_s);
        visit_simd_self!(visit_i8x16_sub_sat_u);
        visit_simd_self!(visit_i8x16_min_s);
        visit_simd_self!(visit_i8x16_min_u);
        visit_simd_self!(visit_i8x16_max_s);
        visit_simd_self!(visit_i8x16_max_u);
        visit_simd_self!(visit_i8x16_avgr_u);
        visit_simd_self!(visit_i16x8_extadd_pairwise_i8x16_s);
        visit_simd_self!(visit_i16x8_extadd_pairwise_i8x16_u);
        visit_simd_self!(visit_i16x8_abs);
        visit_simd_self!(visit_i16x8_neg);
        visit_simd_self!(visit_i16x8_q15mulr_sat_s);
        visit_simd_self!(visit_i16x8_all_true);
        visit_simd_self!(visit_i16x8_bitmask);
        visit_simd_self!(visit_i16x8_narrow_i32x4_s);
        visit_simd_self!(visit_i16x8_narrow_i32x4_u);
        visit_simd_self!(visit_i16x8_extend_low_i8x16_s);
        visit_simd_self!(visit_i16x8_extend_high_i8x16_s);
        visit_simd_self!(visit_i16x8_extend_low_i8x16_u);
        visit_simd_self!(visit_i16x8_extend_high_i8x16_u);
        visit_simd_self!(visit_i16x8_shl);
        visit_simd_self!(visit_i16x8_shr_s);
        visit_simd_self!(visit_i16x8_shr_u);
        visit_simd_self!(visit_i16x8_add);
        visit_simd_self!(visit_i16x8_add_sat_s);
        visit_simd_self!(visit_i16x8_add_sat_u);
        visit_simd_self!(visit_i16x8_sub);
        visit_simd_self!(visit_i16x8_sub_sat_s);
        visit_simd_self!(visit_i16x8_sub_sat_u);
        visit_simd_self!(visit_i16x8_mul);
        visit_simd_self!(visit_i16x8_min_s);
        visit_simd_self!(visit_i16x8_min_u);
        visit_simd_self!(visit_i16x8_max_s);
        visit_simd_self!(visit_i16x8_max_u);
        visit_simd_self!(visit_i16x8_avgr_u);
        visit_simd_self!(visit_i16x8_extmul_low_i8x16_s);
        visit_simd_self!(visit_i16x8_extmul_high_i8x16_s);
        visit_simd_self!(visit_i16x8_extmul_low_i8x16_u);
        visit_simd_self!(visit_i16x8_extmul_high_i8x16_u);
        visit_simd_self!(visit_i32x4_extadd_pairwise_i16x8_s);
        visit_simd_self!(visit_i32x4_extadd_pairwise_i16x8_u);
        visit_simd_self!(visit_i32x4_abs);
        visit_simd_self!(visit_i32x4_neg);
        visit_simd_self!(visit_i32x4_all_true);
        visit_simd_self!(visit_i32x4_bitmask);
        visit_simd_self!(visit_i32x4_extend_low_i16x8_s);
        visit_simd_self!(visit_i32x4_extend_high_i16x8_s);
        visit_simd_self!(visit_i32x4_extend_low_i16x8_u);
        visit_simd_self!(visit_i32x4_extend_high_i16x8_u);
        visit_simd_self!(visit_i32x4_shl);
        visit_simd_self!(visit_i32x4_shr_s);
        visit_simd_self!(visit_i32x4_shr_u);
        visit_simd_self!(visit_i32x4_add);
        visit_simd_self!(visit_i32x4_sub);
        visit_simd_self!(visit_i32x4_mul);
        visit_simd_self!(visit_i32x4_min_s);
        visit_simd_self!(visit_i32x4_min_u);
        visit_simd_self!(visit_i32x4_max_s);
        visit_simd_self!(visit_i32x4_max_u);
        visit_simd_self!(visit_i32x4_dot_i16x8_s);
        visit_simd_self!(visit_i32x4_extmul_low_i16x8_s);
        visit_simd_self!(visit_i32x4_extmul_high_i16x8_s);
        visit_simd_self!(visit_i32x4_extmul_low_i16x8_u);
        visit_simd_self!(visit_i32x4_extmul_high_i16x8_u);
        visit_simd_self!(visit_i64x2_abs);
        visit_simd_self!(visit_i64x2_neg);
        visit_simd_self!(visit_i64x2_all_true);
        visit_simd_self!(visit_i64x2_bitmask);
        visit_simd_self!(visit_i64x2_extend_low_i32x4_s);
        visit_simd_self!(visit_i64x2_extend_high_i32x4_s);
        visit_simd_self!(visit_i64x2_extend_low_i32x4_u);
        visit_simd_self!(visit_i64x2_extend_high_i32x4_u);
        visit_simd_self!(visit_i64x2_shl);
        visit_simd_self!(visit_i64x2_shr_s);
        visit_simd_self!(visit_i64x2_shr_u);
        visit_simd_self!(visit_i64x2_add);
        visit_simd_self!(visit_i64x2_sub);
        visit_simd_self!(visit_i64x2_mul);
        visit_simd_self!(visit_i64x2_extmul_low_i32x4_s);
        visit_simd_self!(visit_i64x2_extmul_high_i32x4_s);
        visit_simd_self!(visit_i64x2_extmul_low_i32x4_u);
        visit_simd_self!(visit_i64x2_extmul_high_i32x4_u);
        visit_simd_self!(visit_f32x4_ceil);
        visit_simd_self!(visit_f32x4_floor);
        visit_simd_self!(visit_f32x4_trunc);
        visit_simd_self!(visit_f32x4_nearest);
        visit_simd_self!(visit_f32x4_abs);
        visit_simd_self!(visit_f32x4_neg);
        visit_simd_self!(visit_f32x4_sqrt);
        visit_simd_self!(visit_f32x4_add);
        visit_simd_self!(visit_f32x4_sub);
        visit_simd_self!(visit_f32x4_mul);
        visit_simd_self!(visit_f32x4_div);
        visit_simd_self!(visit_f32x4_min);
        visit_simd_self!(visit_f32x4_max);
        visit_simd_self!(visit_f32x4_pmin);
        visit_simd_self!(visit_f32x4_pmax);
        visit_simd_self!(visit_f64x2_ceil);
        visit_simd_self!(visit_f64x2_floor);
        visit_simd_self!(visit_f64x2_trunc);
        visit_simd_self!(visit_f64x2_nearest);
        visit_simd_self!(visit_f64x2_abs);
        visit_simd_self!(visit_f64x2_neg);
        visit_simd_self!(visit_f64x2_sqrt);
        visit_simd_self!(visit_f64x2_add);
        visit_simd_self!(visit_f64x2_sub);
        visit_simd_self!(visit_f64x2_mul);
        visit_simd_self!(visit_f64x2_div);
        visit_simd_self!(visit_f64x2_min);
        visit_simd_self!(visit_f64x2_max);
        visit_simd_self!(visit_f64x2_pmin);
        visit_simd_self!(visit_f64x2_pmax);
        visit_simd_self!(visit_i32x4_trunc_sat_f32x4_s);
        visit_simd_self!(visit_i32x4_trunc_sat_f32x4_u);
        visit_simd_self!(visit_f32x4_convert_i32x4_s);
        visit_simd_self!(visit_f32x4_convert_i32x4_u);
        visit_simd_self!(visit_i32x4_trunc_sat_f64x2_s_zero);
        visit_simd_self!(visit_i32x4_trunc_sat_f64x2_u_zero);
        visit_simd_self!(visit_f64x2_convert_low_i32x4_s);
        visit_simd_self!(visit_f64x2_convert_low_i32x4_u);
        visit_simd_self!(visit_f32x4_demote_f64x2_zero);
        visit_simd_self!(visit_f64x2_promote_low_f32x4);
        visit_simd_self!(visit_i8x16_relaxed_swizzle);
        visit_simd_self!(visit_i32x4_relaxed_trunc_f32x4_s);
        visit_simd_self!(visit_i32x4_relaxed_trunc_f32x4_u);
        visit_simd_self!(visit_i32x4_relaxed_trunc_f64x2_s_zero);
        visit_simd_self!(visit_i32x4_relaxed_trunc_f64x2_u_zero);
        visit_simd_self!(visit_f32x4_relaxed_madd);
        visit_simd_self!(visit_f32x4_relaxed_nmadd);
        visit_simd_self!(visit_f64x2_relaxed_madd);
        visit_simd_self!(visit_f64x2_relaxed_nmadd);
        visit_simd_self!(visit_i8x16_relaxed_laneselect);
        visit_simd_self!(visit_i16x8_relaxed_laneselect);
        visit_simd_self!(visit_i32x4_relaxed_laneselect);
        visit_simd_self!(visit_i64x2_relaxed_laneselect);
        visit_simd_self!(visit_f32x4_relaxed_min);
        visit_simd_self!(visit_f32x4_relaxed_max);
        visit_simd_self!(visit_f64x2_relaxed_min);
        visit_simd_self!(visit_f64x2_relaxed_max);
        visit_simd_self!(visit_i16x8_relaxed_q15mulr_s);
        visit_simd_self!(visit_i16x8_relaxed_dot_i8x16_i7x16_s);
        visit_simd_self!(visit_i32x4_relaxed_dot_i8x16_i7x16_add_s);
    };
}

impl<'ctx> VisitOperator<'ctx> for ModuleContext<'ctx> {
    type Output = Result<()>;

    visit_proposal_threads!();

    visit_simd!();

    // 2.4.8. Control Instructions

    fn visit_unreachable(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_trap(TrapEnum::UnreachableCodeReached)?;
        self.create_unreachable_block()?;
        Ok(())
    }

    fn visit_nop(&mut self) -> Self::Output {
        Ok(())
    }

    fn visit_block(&mut self, blockty: BlockType) -> Self::Output {
        ignore_unreachable_code!(self);
        let ty = self.block_to_func_ty(blockty);
        self.enter_block(BlockInstType::Block { result: vec![] }, ty.clone())?;
        let this_block = self.get_block(0)?;
        self.builder.build_unconditional_branch(this_block)?;
        if !ty.results().is_empty() {
            let then_block = self.get_block(1)?;
            self.builder.position_at_end(then_block);
            let name = format!("block{}_param", self.block_depth());
            let result = ty.results();
            for i in 0..result.len() {
                let phi = self
                    .builder
                    .build_phi(self.map_wasm_type(result[i]), &name)?;
                match &mut self.get_block_frame_mut(0)?.inst {
                    BlockInstType::Block { result } => result.push(phi),
                    _ => unreachable!(),
                }
            }
        }
        self.builder.position_at_end(this_block);
        Ok(())
    }

    fn visit_loop(&mut self, blockty: BlockType) -> Self::Output {
        ignore_unreachable_code!(self);
        let ty = self.block_to_func_ty(blockty);
        let incoming_block = self.last_block();
        self.enter_block(
            BlockInstType::Loop {
                params: vec![],
                label: self.last_block(), // replaced by enter_block to this_block;
            },
            ty.clone(),
        )?;
        let this_block = self.last_block();
        self.builder.build_unconditional_branch(this_block)?;
        self.builder.position_at_end(this_block);
        if !ty.params().is_empty() {
            let name = format!("loop{}_param", self.block_depth());
            let param = ty.params();
            let frame_base = self.frame().len() - param.len();
            for i in 0..param.len() {
                let ty = param[i];
                let phi = self.builder.build_phi(self.map_wasm_type(ty), &name)?;
                match &mut self.get_block_frame_mut(0)?.inst {
                    BlockInstType::Loop { params, .. } => params.push(phi),
                    _ => unreachable!(),
                }
                let val = self.frame()[frame_base + i].clone().into_val();
                phi.add_incoming(&[(&val, incoming_block)]);
                let val = phi.as_basic_value();
                self.frame_mut()[frame_base + i] = Self::basic_value_to_frame(val, ty)?;
            }
        }
        Ok(())
    }

    fn visit_if(&mut self, blockty: BlockType) -> Self::Output {
        let ty = self.block_to_func_ty(blockty);
        let double_unreachable = self.block_is_unreachable(1).ok() == Some(true);
        let cond = if !double_unreachable {
            self.get_i32_to_i1()?
        } else {
            self.ctx.i32_type().const_zero()
        };
        self.enter_block(
            BlockInstType::If {
                params: vec![],
                result: vec![],
                else_block: self.last_block(), // replaced by enter_block to new_block;
            },
            ty.clone(),
        )?;
        // unreachable if block in unreachable block
        if double_unreachable {
            return Ok(());
        }
        let then_block = self.last_block();
        let else_block = match &self.get_block_frame(0)?.inst {
            BlockInstType::If { else_block, .. } => *else_block,
            _ => unreachable!(),
        };
        let end_block = self.get_block(1)?;
        self.builder
            .build_conditional_branch(cond, then_block, else_block)?;
        if !ty.results().is_empty() {
            self.builder.position_at_end(end_block);
            let name = format!("if_else{}_result", self.block_depth());
            let result = ty.results();
            for i in 0..result.len() {
                let ty = result[i];
                let phi = self.builder.build_phi(self.map_wasm_type(ty), &name)?;
                match &mut self.get_block_frame_mut(0)?.inst {
                    BlockInstType::If { result, .. } => result.push(phi),
                    _ => unreachable!(),
                }
            }
        }
        if !ty.params().is_empty() {
            let frame_base = self.frame().len() - ty.params().len();
            let frames = self.frame()[frame_base..].to_vec();
            match &mut self.get_block_frame_mut(0)?.inst {
                BlockInstType::If { params, .. } => params.extend_from_slice(&frames),
                _ => unreachable!(),
            }
        }
        self.builder.position_at_end(then_block);
        Ok(())
    }

    fn visit_else(&mut self) -> Self::Output {
        let (else_block, is_unreachable) = self.current_mut().enter_else()?;
        if !is_unreachable {
            self.builder
                .build_unconditional_branch(self.get_block(1)?)?;
        }
        self.builder.position_at_end(else_block);
        Ok(())
    }

    fn visit_try(&mut self, blockty: BlockType) -> Self::Output {
        todo!("unimplemented phase 3 proposal: exception-handling")
    }

    fn visit_catch(&mut self, tag_index: u32) -> Self::Output {
        todo!("unimplemented phase 3 proposal: exception-handling")
    }

    fn visit_throw(&mut self, tag_index: u32) -> Self::Output {
        todo!("unimplemented phase 3 proposal: exception-handling")
    }

    fn visit_rethrow(&mut self, relative_depth: u32) -> Self::Output {
        todo!("unimplemented phase 3 proposal: exception-handling")
    }

    fn visit_end(&mut self) -> Self::Output {
        let (inst, is_unreachable) = self.current_mut().exit_block()?;
        match inst {
            BlockInstType::Func => {
                if !is_unreachable {
                    return self.build_return();
                }
            }
            BlockInstType::Loop { .. }
            | BlockInstType::Block { .. }
            | BlockInstType::Else { .. } => {
                let target = self.last_block();
                if !is_unreachable {
                    self.builder.build_unconditional_branch(target)?;
                }
                self.builder.position_at_end(target);
            }
            BlockInstType::If {
                params,
                result,
                else_block,
            } => {
                let target = self.last_block();
                if !is_unreachable {
                    self.builder.build_unconditional_branch(target)?;
                }
                self.builder.position_at_end(else_block);
                self.builder.build_unconditional_branch(target)?;
                self.builder.position_at_end(target);
            }
        }
        Ok(())
    }

    fn visit_br(&mut self, relative_depth: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let target_block = self.add_br_target_and_get_block(relative_depth)?;
        let val = self.builder.build_unconditional_branch(target_block)?;
        self.create_unreachable_block()?;
        Ok(())
    }

    fn visit_br_if(&mut self, relative_depth: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let cond = self.get_i32_to_i1()?;
        let current_block = self.last_block();
        let target_block = self.add_br_target_and_get_block(relative_depth)?;
        let else_name = format!("b{}{}", self.block_depth() - 1, self.last_frame_name());
        let else_block = self.ctx.insert_basic_block_after(current_block, &else_name);
        self.builder
            .build_conditional_branch(cond, target_block, else_block)?;
        self.append_basic_block(0, else_block);
        self.builder.position_at_end(else_block);
        Ok(())
    }

    fn visit_br_table(&mut self, targets: BrTable<'ctx>) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("br_table")?.get_i32()?;
        let mut cases = vec![];
        let mut maps = HashMap::new();
        for (val, depth) in targets.targets().enumerate() {
            let depth = depth?;
            let target_block = if !maps.contains_key(&depth) {
                let block = self.add_br_target_and_get_block(depth)?;
                maps.insert(depth, block);
                block
            } else {
                self.add_br_table_target(depth)?;
                *maps.get(&depth).unwrap()
            };
            let val = self.ctx.i32_type().const_int(val as u64, false);
            cases.push((val, target_block));
        }
        let default_depth = targets.default();
        let else_block = if maps.contains_key(&default_depth) {
            self.add_br_table_target(default_depth)?;
            *maps.get(&default_depth).unwrap()
        } else {
            self.add_br_target_and_get_block(default_depth)?
        };
        let switch = self.builder.build_switch(val, else_block, &cases)?;
        self.create_unreachable_block()?;
        Ok(())
    }

    fn visit_return(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_return()?;
        self.create_unreachable_block()?;
        Ok(())
    }

    fn visit_call(&mut self, function_index: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let (ptr, ty) = if (function_index as usize) < self.vmctx.import_funcs.len() {
            let func = &self.vmctx.import_funcs[function_index as usize];
            (func.ptr, func.ty.clone())
        } else if (function_index as usize) < self.vmctx.import_funcs.len() + self.funcs.len() {
            let real_func = function_index as usize - self.vmctx.import_funcs.len();
            let func = &self.funcs[real_func];
            (func.ptr, func.ty.clone())
        } else {
            bail!("call: function index out of bound")
        };
        let mut args = vec![];
        for param in ty.params() {
            let val = self.frame_pop().context("call")?;
            let val = match val {
                FrameValue::I32(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::I64(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::F32(float) => BasicMetadataValueEnum::FloatValue(float),
                FrameValue::F64(float) => BasicMetadataValueEnum::FloatValue(float),
                _ => todo!("v128 or ref"),
            };
            args.push(val)
        }
        if self.vmctx.vmctx_mode == VMContextMode::FirstParam {
            let vmctx = self.get_current_vmctx_ptr()?.into();
            args.push(vmctx)
        }
        args.reverse();
        let val = self.builder.build_call(ptr, &args, "call")?;
        if !ty.results().is_empty() {
            let val = val.try_as_basic_value().expect_left("non void func");
            self.frame_push(Self::basic_value_to_frame(val, ty.results()[0])?);
        }
        Ok(())
    }

    fn visit_call_indirect(
        &mut self,
        type_index: u32,
        table_index: u32,
        table_byte: u8,
    ) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("call_indirect")?.get_i32()?;
        // FIXME: what's table_byte
        let vmctx = self.get_current_vmctx_ptr()?;
        let table_index = table_index as usize;
        ensure!(
            table_index < self.vmctx.tables.len(),
            "table index out of bound"
        );
        let table = self.vmctx.tables[table_index].clone();
        let len = if table.indirect {
            let ptr = self.build_get_current_vmctx(
                table.len_ptr,
                &format!("table{}_len_ptr_ptr", table_index),
            )?;
            let ptr = self
                .builder
                .build_load(self.ptr_ty(), ptr, &format!("table{}_len_ptr", table_index))?
                .into_pointer_value();
            let val = self.builder.build_load(
                self.ctx.i32_type(),
                ptr,
                &format!("table{}_len", table_index),
            )?;
            val.into_int_value()
        } else {
            self.ctx.i32_type().const_int(table.initial as _, false)
        };
        let outofbound =
            self.builder
                .build_int_compare(IntPredicate::UGE, val, len, "table_outofbound")?;
        self.trap_if(outofbound, TrapEnum::TableOutOfBounds)?;

        let mut table_ptr = self
            .builder
            .build_struct_gep(
                self.vmctx.ty,
                vmctx,
                table.index,
                &format!("table{}_ptr", table_index),
            )
            .map_err(|_| anyhow!("table index out of bound"))?;
        if table.indirect {
            table_ptr = self
                .builder
                .build_load(
                    self.ptr_ty(),
                    table_ptr,
                    &format!("table{}_resizable_ptr", table_index),
                )?
                .into_pointer_value();
        }
        let table_item_ptr = unsafe {
            self.builder
                .build_gep(self.vmctx.funcref, table_ptr, &[val], "call_indirect.ptr")?
        };
        if table.indirect {
            let type_check = self.get_wasm_type_check();
            self.builder.build_call(
                type_check,
                &[
                    self.get_current_vmctx_ptr()?.into(),
                    self.ctx.i32_type().const_int(type_index as _, false).into(),
                    table_item_ptr.into(),
                ],
                "type_check",
            )?;
        } else {
            let table_item_ty_ptr = self.builder.build_struct_gep(
                self.vmctx.funcref,
                table_item_ptr,
                VMFUNCREF_TYPE_INDEX,
                "call_indirect.ty.ptr",
            )?;
            let table_item_ty = self
                .builder
                .build_load(self.ctx.i32_type(), table_item_ty_ptr, "call_indirect.ty")?
                .into_int_value();
            let ty_neq = self.builder.build_int_compare(
                IntPredicate::NE,
                table_item_ty,
                self.ctx.i32_type().const_int(type_index as _, false),
                "call_indirect.type_mismatch",
            )?;
            self.trap_if(ty_neq, TrapEnum::BadSignature)?;
        }
        let func_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            table_item_ptr,
            VMFUNCREF_NATIVE_CALL,
            "call_indirect.native_call.ptr",
        )?;
        let function_pointer = self
            .builder
            .build_load(self.ptr_ty(), func_ptr, "call_indirect.native_call")?
            .into_pointer_value();
        let vmctx_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            table_item_ptr,
            VMFUNCREF_VMCTX,
            "call_indirect.native_call.ptr",
        )?;
        let vmctx = self
            .builder
            .build_load(self.ptr_ty(), vmctx_ptr, "call_indirect.vmctx")?
            .into_pointer_value();
        let mut args = vec![];
        let ty = self.types[type_index as usize].to_owned();
        for param in ty.params() {
            let val = self.frame_pop().context("call")?;
            let val = match val {
                FrameValue::I32(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::I64(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::F32(float) => BasicMetadataValueEnum::FloatValue(float),
                FrameValue::F64(float) => BasicMetadataValueEnum::FloatValue(float),
                _ => todo!("unimplement: ref"),
            };
            args.push(val)
        }
        if self.vmctx.vmctx_mode == VMContextMode::FirstParam {
            args.push(vmctx.into())
        }
        args.reverse();
        let function_type = self.map_func_ty_to_llvm(&ty);
        let val = self.builder.build_indirect_call(
            function_type,
            function_pointer,
            &args,
            "call_indirect",
        )?;
        if !ty.results().is_empty() {
            let val = val.try_as_basic_value().expect_left("non void func");
            self.frame_push(Self::basic_value_to_frame(val, ty.results()[0])?);
        }
        Ok(())
    }

    fn visit_return_call(&mut self, function_index: u32) -> Self::Output {
        todo!("unimplemented phase 4 proposal: tail-call")
    }

    fn visit_return_call_indirect(&mut self, type_index: u32, table_index: u32) -> Self::Output {
        todo!("unimplemented phase 4 proposal: tail-call")
    }

    fn visit_delegate(&mut self, relative_depth: u32) -> Self::Output {
        todo!("unimplemented phase 3 proposal: exception-handling")
    }

    fn visit_catch_all(&mut self) -> Self::Output {
        todo!("unimplemented phase 3 proposal: exception-handling")
    }

    // 2.4.4. Parametric Instructions

    fn visit_drop(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.frame_pop().context("drop").map(|_| ())
    }

    fn visit_select(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let cond = self.get_i32_to_i1()?;
        let val0 = self.frame_pop().context("select")?;
        let val1 = self.frame_pop().context("select")?;
        ensure!(val1.ty() == val0.ty(), "mismatch type on select");
        ensure!(
            matches!(
                val1.ty(),
                ValType::I32 | ValType::I64 | ValType::F32 | ValType::F64 | ValType::V128
            ),
            "non typed select with ref type"
        );
        let ty = val0.ty();
        let val1 = val1.into_val();
        let val0 = val0.into_val();
        let val = self.builder.build_select(cond, val1, val0, "select")?;
        self.frame_push(Self::basic_value_to_frame(val, ty)?);
        Ok(())
    }

    // wasm 2.0: reference-types
    fn visit_typed_select(&mut self, ty: ValType) -> Self::Output {
        ignore_unreachable_code!(self);
        let cond = self.get_i32_to_i1()?;
        let val0 = self.frame_pop().context("select")?;
        let val1 = self.frame_pop().context("select")?;
        ensure!(val1.ty() == val0.ty(), "mismatch type on select");
        ensure!(val1.ty() == ty, "mismatch type on select");
        let val1 = val1.into_val();
        let val0 = val0.into_val();
        let val = self
            .builder
            .build_select(cond, val1, val0, "typed_select")?;
        self.frame_push(Self::basic_value_to_frame(val, ty)?);
        Ok(())
    }

    // 2.4.5. Variable Instructions

    fn visit_local_get(&mut self, local_index: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let (ptr, ty) = self.get_local_ty(local_index)?;
        let val = self.builder.build_load(
            self.map_wasm_type(ty),
            ptr,
            &format!("local_{}", local_index),
        )?;
        self.frame_push(Self::basic_value_to_frame(val, ty)?);
        Ok(())
    }

    fn visit_local_set(&mut self, local_index: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("local.set")?;
        let local = self.get_local(local_index, val.ty())?;
        self.builder.build_store(local, val.into_val())?;
        Ok(())
    }

    fn visit_local_tee(&mut self, local_index: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame().last().context("local.tee")?.to_owned();
        let local = self.get_local(local_index, val.ty())?;
        self.builder.build_store(local, val.into_val())?;
        Ok(())
    }

    fn visit_global_get(&mut self, index: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        match self
            .vmctx
            .globals
            .get(index as usize)
            .context("global.get")?
        {
            AOTGlobal::Const(g) => {
                let val = g.to_frame_value(&self.ctx);
                self.frame_push(val);
            }
            AOTGlobal::Mut(g) | AOTGlobal::ConstImport(g) => {
                let mut ptr =
                    self.build_get_current_vmctx(g.index, &format!("global{}_ptr", index))?;
                let ty = g.ty;
                if g.indirect {
                    ptr = self
                        .builder
                        .build_load(self.ptr_ty(), ptr, &format!("global{}_export_ptr", index))?
                        .into_pointer_value();
                }
                let val = self
                    .builder
                    .build_load(self.map_wasm_type(ty), ptr, "global.get")?;
                self.frame_push(Self::basic_value_to_frame(val, ty)?);
            }
        }
        Ok(())
    }

    fn visit_global_set(&mut self, index: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("global.set")?;
        match self
            .vmctx
            .globals
            .get(index as usize)
            .context("global.get")?
        {
            AOTGlobal::Const(_) | AOTGlobal::ConstImport(_) => {
                bail!("Can't set const global")
            }
            AOTGlobal::Mut(g) => {
                let mut ptr =
                    self.build_get_current_vmctx(g.index, &format!("global{}_ptr", index))?;
                let ty = g.ty;
                if g.indirect {
                    ptr = self
                        .builder
                        .build_load(self.ptr_ty(), ptr, &format!("global{}_export_ptr", index))?
                        .into_pointer_value();
                }
                ensure!(val.ty() == ty, "mismatch type");
                self.builder.build_store(ptr, val.into_val())?;
            }
        }
        Ok(())
    }

    //    2.4.7. Memory Instructions

    fn visit_i32_load(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 4, "i32.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i32_type(), ptr, "i32.load")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = Self::basic_value_to_frame(val, ValType::I32)?;
        self.frame_push(val);
        Ok(())
    }

    fn visit_i64_load(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 8, "i64.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i64_type(), ptr, "i64.load")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = Self::basic_value_to_frame(val, ValType::I64)?;
        self.frame_push(val);
        Ok(())
    }

    fn visit_f32_load(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 4, "f32.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.f32_type(), ptr, "f32.load")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = Self::basic_value_to_frame(val, ValType::F32)?;
        self.frame_push(val);
        Ok(())
    }

    fn visit_f64_load(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 8, "f64.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.f64_type(), ptr, "f64.load")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = Self::basic_value_to_frame(val, ValType::F64)?;
        self.frame_push(val);
        Ok(())
    }

    fn visit_i32_load8_s(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 1, "i32.load.ptr")?;
        let val = self.builder.build_load(self.ctx.i8_type(), ptr, "load8")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_s_extend(
            val.into_int_value(),
            self.ctx.i32_type(),
            "i32.load8_s",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_load8_u(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 1, "i32.load.ptr")?;
        let val = self.builder.build_load(self.ctx.i8_type(), ptr, "load8")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_z_extend(
            val.into_int_value(),
            self.ctx.i32_type(),
            "i32.load8_u",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_load16_s(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 2, "i32.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i16_type(), ptr, "load16")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_s_extend(
            val.into_int_value(),
            self.ctx.i32_type(),
            "i32.load16_s",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_load16_u(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 2, "i32.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i16_type(), ptr, "load16")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_z_extend(
            val.into_int_value(),
            self.ctx.i32_type(),
            "i32.load16_u",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_load8_s(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 1, "i64.load.ptr")?;
        let val = self.builder.build_load(self.ctx.i8_type(), ptr, "load8")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_s_extend(
            val.into_int_value(),
            self.ctx.i64_type(),
            "i64.load8_s",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_load8_u(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 1, "i64.load.ptr")?;
        let val = self.builder.build_load(self.ctx.i8_type(), ptr, "load8")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_z_extend(
            val.into_int_value(),
            self.ctx.i64_type(),
            "i64.load8_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_load16_s(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 2, "i64.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i16_type(), ptr, "load16")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_s_extend(
            val.into_int_value(),
            self.ctx.i64_type(),
            "i64.load16_s",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_load16_u(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 2, "i64.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i16_type(), ptr, "load16")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_z_extend(
            val.into_int_value(),
            self.ctx.i64_type(),
            "i64.load16_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_load32_s(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 4, "i64.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i32_type(), ptr, "load32")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_s_extend(
            val.into_int_value(),
            self.ctx.i64_type(),
            "i64.load32_s",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_load32_u(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let ptr = self.get_memory_ptr(&memarg, 4, "i64.load.ptr")?;
        let val = self
            .builder
            .build_load(self.ctx.i32_type(), ptr, "load32")?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_alignment(2u32.pow(memarg.align as u32))
            .unwrap();
        let val = self.builder.build_int_z_extend(
            val.into_int_value(),
            self.ctx.i64_type(),
            "i64.load32_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i32_store(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.store")?.get_i32()?;
        let ptr = self.get_memory_ptr(&memarg, 4, "i32.store.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i64_store(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.store")?.get_i64()?;
        let ptr = self.get_memory_ptr(&memarg, 8, "i64.store.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_f32_store(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.store")?.get_f32()?;
        let ptr = self.get_memory_ptr(&memarg, 4, "f32.store.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_f64_store(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.store")?.get_f64()?;
        let ptr = self.get_memory_ptr(&memarg, 8, "f64.store.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i32_store8(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.store8")?.get_i32()?;
        let val = self
            .builder
            .build_int_cast(val, self.ctx.i8_type(), "i32.store8")?;
        let ptr = self.get_memory_ptr(&memarg, 1, "i32.store8.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i32_store16(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.store16")?.get_i32()?;
        let val = self
            .builder
            .build_int_cast(val, self.ctx.i16_type(), "i32.store16")?;
        let ptr = self.get_memory_ptr(&memarg, 2, "i32.store16.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i64_store8(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.store8")?.get_i64()?;
        let val = self
            .builder
            .build_int_cast(val, self.ctx.i8_type(), "i64.store8")?;
        let ptr = self.get_memory_ptr(&memarg, 1, "i64.store8.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i64_store16(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.store16")?.get_i64()?;
        let val = self
            .builder
            .build_int_cast(val, self.ctx.i16_type(), "i64.store16")?;
        let ptr = self.get_memory_ptr(&memarg, 2, "i64.store16.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i64_store32(&mut self, memarg: MemArg) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.store32")?.get_i64()?;
        let val = self
            .builder
            .build_int_cast(val, self.ctx.i32_type(), "i64.store32")?;
        let ptr = self.get_memory_ptr(&memarg, 4, "i64.store32.ptr")?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_memory_size(&mut self, mem: u32, mem_byte: u8) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.get_memory_page_num()?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_memory_grow(&mut self, mem: u32, mem_byte: u8) -> Self::Output {
        ensure!(mem == 0, "don't support multi-memory");
        ensure!(mem_byte == 0, "TODO");
        ignore_unreachable_code!(self);
        let size = self.frame_pop().context("memory.grow")?.get_i32()?;
        let get_func = self.get_wasm_memory_grow();
        let func = self.builder.build_call(
            get_func,
            &[self.get_current_vmctx_ptr()?.into(), size.into()],
            "memory.grow.old",
        )?;
        let val = func.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // 2.4.1. Numeric Instructions

    fn visit_i32_const(&mut self, value: i32) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.ctx.i32_type().const_int(value as u64, false);
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_const(&mut self, value: i64) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.ctx.i64_type().const_int(value as u64, false);
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_f32_const(&mut self, value: Ieee32) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self
            .ctx
            .f32_type()
            .const_float(f32::from_bits(value.bits()) as f64);
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f64_const(&mut self, value: Ieee64) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self
            .ctx
            .f64_type()
            .const_float(f64::from_bits(value.bits()));
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    // 4.4.2. Reference Instructions

    // wasm 2.0 reference_types
    fn visit_ref_null(&mut self, hty: HeapType) -> Self::Output {
        todo!("ref")
    }

    // wasm 2.0 reference_types
    fn visit_ref_is_null(&mut self) -> Self::Output {
        todo!("ref")
    }

    // wasm 2.0 reference_types
    fn visit_ref_func(&mut self, function_index: u32) -> Self::Output {
        todo!("ref")
    }

    // 2.4.1. Numeric Instructions

    fn visit_i32_eqz(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.eqz")?.get_i32()?;
        let zero = self.ctx.i32_type().const_zero();
        let val = self
            .builder
            .build_int_compare(IntPredicate::EQ, zero, val, "i32.eqz")?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_eq(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.eq", IntPredicate::EQ)
    }

    fn visit_i32_ne(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.ne", IntPredicate::NE)
    }

    fn visit_i32_lt_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.lt_s", IntPredicate::SLT)
    }

    fn visit_i32_lt_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.lt_u", IntPredicate::ULT)
    }

    fn visit_i32_gt_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.gt_s", IntPredicate::SGT)
    }

    fn visit_i32_gt_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.gt_u", IntPredicate::UGT)
    }

    fn visit_i32_le_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.le_s", IntPredicate::SLE)
    }

    fn visit_i32_le_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.le_u", IntPredicate::ULE)
    }

    fn visit_i32_ge_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.ge_s", IntPredicate::SGE)
    }

    fn visit_i32_ge_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i32_binop("i32.ge_u", IntPredicate::UGE)
    }

    fn visit_i64_eqz(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.eqz")?.get_i64()?;
        let zero = self.ctx.i64_type().const_zero();
        let val = self
            .builder
            .build_int_compare(IntPredicate::EQ, zero, val, "i64.eqz")?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_eq(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.eq", IntPredicate::EQ)
    }

    fn visit_i64_ne(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.ne", IntPredicate::NE)
    }

    fn visit_i64_lt_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.lt_s", IntPredicate::SLT)
    }

    fn visit_i64_lt_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.lt_u", IntPredicate::ULT)
    }

    fn visit_i64_gt_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.gt_s", IntPredicate::SGT)
    }

    fn visit_i64_gt_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.gt_u", IntPredicate::UGT)
    }

    fn visit_i64_le_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.le_s", IntPredicate::SLE)
    }

    fn visit_i64_le_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.le_u", IntPredicate::ULE)
    }

    fn visit_i64_ge_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.ge_s", IntPredicate::SGE)
    }

    fn visit_i64_ge_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_i64_binop("i64.ge_u", IntPredicate::UGE)
    }

    fn visit_f32_eq(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        // Returns true if `left` == `right` and neither are NaN
        self.build_f32_binop("f32.eq", FloatPredicate::OEQ)
    }

    fn visit_f32_ne(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        // Returns true if `left` != `right` or either is NaN
        self.build_f32_binop("f32.ne", FloatPredicate::UNE)
    }

    fn visit_f32_lt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f32_binop("f32.lt", FloatPredicate::OLT)
    }

    fn visit_f32_gt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f32_binop("f32.gt", FloatPredicate::OGT)
    }

    fn visit_f32_le(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f32_binop("f32.le", FloatPredicate::OLE)
    }

    fn visit_f32_ge(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f32_binop("f32.ge", FloatPredicate::OGE)
    }

    fn visit_f64_eq(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f64_binop("f64.eq", FloatPredicate::OEQ)
    }

    fn visit_f64_ne(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f64_binop("f64.ne", FloatPredicate::UNE)
    }

    fn visit_f64_lt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f64_binop("f64.lt", FloatPredicate::OLT)
    }

    fn visit_f64_gt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f64_binop("f64.gt", FloatPredicate::OGT)
    }

    fn visit_f64_le(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f64_binop("f64.le", FloatPredicate::OLE)
    }

    fn visit_f64_ge(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        self.build_f64_binop("f64.ge", FloatPredicate::OGE)
    }

    fn visit_i32_clz(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.clz")?.get_i32()?;
        let ctlz = Intrinsic::find("llvm.ctlz").context("llvm.ctlz")?;
        let ctlz = ctlz
            .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i32_type())])
            .context("llvm.ctlz.i32")?;
        let const_false = self.ctx.bool_type().const_zero();
        let val = self.builder.build_call(
            ctlz,
            &[val.into(), BasicMetadataValueEnum::IntValue(const_false)],
            "i32.clz",
        )?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_i32_ctz(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.ctz")?.get_i32()?;
        let cttz = Intrinsic::find("llvm.cttz").context("llvm.cttz")?;
        let cttz = cttz
            .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i32_type())])
            .context("llvm.cttz.i32")?;
        let const_false = self.ctx.bool_type().const_zero();
        let val = self.builder.build_call(
            cttz,
            &[val.into(), BasicMetadataValueEnum::IntValue(const_false)],
            "i32.ctz",
        )?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_i32_popcnt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.popcnt")?.get_i32()?;
        let cttz = Intrinsic::find("llvm.ctpop").context("llvm.ctpop")?;
        let cttz = cttz
            .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i32_type())])
            .context("llvm.ctpop.i32")?;
        let val = self.builder.build_call(cttz, &[val.into()], "i32.popcnt")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_i32_add(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.add")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.add")?.get_i32()?;
        let val = self.builder.build_int_add(val1, val2, "i32.add")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_sub(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.sub")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.sub")?.get_i32()?;
        let val = self.builder.build_int_sub(val1, val2, "i32.sub")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_mul(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.mul")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.mul")?.get_i32()?;
        let val = self.builder.build_int_mul(val1, val2, "i32.mul")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_div_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.div_s")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.div_s")?.get_i32()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i32_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let lhs_is_min = self.builder.build_int_compare(
            IntPredicate::EQ,
            val1,
            self.ctx.i32_type().const_int(i32::MIN as u64, false),
            "is_i32_min",
        )?;
        let rhs_is_minus_one = self.builder.build_int_compare(
            IntPredicate::EQ,
            val2,
            self.ctx.i32_type().const_int((-1i32) as u64, false),
            "is_minus_one",
        )?;
        let will_overflow = self
            .builder
            .build_and(lhs_is_min, rhs_is_minus_one, "int_overflow")?;
        self.trap_if(will_overflow, TrapEnum::IntegerOverflow)?;
        let val = self.builder.build_int_signed_div(val1, val2, "i32.div_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_div_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.div_u")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.div_u")?.get_i32()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i32_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let val = self
            .builder
            .build_int_unsigned_div(val1, val2, "i32.div_u")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_rem_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.rem_s")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.rem_s")?.get_i32()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i32_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let rhs_is_minus_one = self.builder.build_int_compare(
            IntPredicate::EQ,
            val2,
            self.ctx.i32_type().const_int((-1i32) as u64, false),
            "is_minus_one",
        )?;
        let current_block = self.last_block();
        let normal_block = self
            .ctx
            .insert_basic_block_after(current_block, "rem_s_normal");
        let then_name = format!("b{}{}", self.block_depth(), self.last_frame_name());
        let then_block = self.ctx.insert_basic_block_after(normal_block, &then_name);
        self.builder
            .build_conditional_branch(rhs_is_minus_one, then_block, normal_block)?;
        self.builder.position_at_end(normal_block);
        let val = self.builder.build_int_signed_rem(val1, val2, "i32.rem_s")?;
        self.builder.build_unconditional_branch(then_block)?;
        self.append_basic_block(0, then_block);
        self.builder.position_at_end(then_block);
        let phi = self
            .builder
            .build_phi(self.ctx.i32_type(), "i32.rem_s.final")?;
        phi.add_incoming(&[
            (&self.ctx.i32_type().const_zero(), current_block),
            (&val, normal_block),
        ]);
        self.frame_push(FrameValue::I32(phi.as_basic_value().into_int_value()));
        Ok(())
    }

    fn visit_i32_rem_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.rem_u")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.rem_u")?.get_i32()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i32_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let val = self
            .builder
            .build_int_unsigned_rem(val1, val2, "i32.rem_u")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_and(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val = self.builder.build_and(val1, val2, "i32.and")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_or(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val = self.builder.build_or(val1, val2, "i32.or")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_xor(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.xor")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.xor")?.get_i32()?;
        let val = self.builder.build_xor(val1, val2, "i32.xor")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_shl(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.shl")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.shl")?.get_i32()?;
        let val = self.builder.build_left_shift(val1, val2, "i32.shl")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_shr_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.shr_s")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.shr_s")?.get_i32()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, true, "i32.shr_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_shr_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i32.shr_u")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.shr_u")?.get_i32()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, false, "i32.shr_u")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_rotl(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let left = self.frame_pop().context("i32.rotl")?.get_i32()?;
        let val = self.frame_pop().context("i32.rotl")?.get_i32()?;
        let const32 = self.ctx.i32_type().const_int(32, false);
        let right = self
            .builder
            .build_int_sub(const32, left, "i32.rotl.right")?; // 32 - left
        let hi = self.builder.build_left_shift(val, left, "i32.rotl.hi")?; // val << left
        let lo = self
            .builder
            .build_right_shift(val, right, false, "i32.rotl.lo")?; // val >> (32 - left)
        let val = self.builder.build_or(hi, lo, "i32.rotl")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_rotr(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let right = self.frame_pop().context("i32.rotr")?.get_i32()?;
        let val = self.frame_pop().context("i32.rotr")?.get_i32()?;
        let const32 = self.ctx.i32_type().const_int(32, false);
        let left = self
            .builder
            .build_int_sub(const32, right, "i32.rotr.right")?; // 32 - right
        let hi = self.builder.build_left_shift(val, right, "i32.rotr.hi")?; // val << right
        let lo = self
            .builder
            .build_right_shift(val, left, false, "i32.rotr.lo")?; // val >> (32 - right)
        let val = self.builder.build_or(hi, lo, "i32.rotr")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_clz(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.clz")?.get_i64()?;
        let ctlz = Intrinsic::find("llvm.ctlz").context("llvm.ctlz")?;
        let ctlz = ctlz
            .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i64_type())])
            .context("llvm.ctlz.i64")?;
        let const_false = self.ctx.bool_type().const_zero();
        let val = self.builder.build_call(
            ctlz,
            &[val.into(), BasicMetadataValueEnum::IntValue(const_false)],
            "i64.clz",
        )?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    fn visit_i64_ctz(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.ctz")?.get_i64()?;
        let cttz = Intrinsic::find("llvm.cttz").context("llvm.cttz")?;
        let cttz = cttz
            .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i64_type())])
            .context("llvm.cttz.i64")?;
        let const_false = self.ctx.bool_type().const_zero();
        let val = self.builder.build_call(
            cttz,
            &[val.into(), BasicMetadataValueEnum::IntValue(const_false)],
            "i64.ctz",
        )?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    fn visit_i64_popcnt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.popcnt")?.get_i64()?;
        let cttz = Intrinsic::find("llvm.ctpop").context("llvm.ctpop")?;
        let cttz = cttz
            .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i64_type())])
            .context("llvm.ctpop.i64")?;
        let val = self.builder.build_call(cttz, &[val.into()], "i64.popcnt")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    fn visit_i64_add(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.add")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.add")?.get_i64()?;
        let val = self.builder.build_int_add(val1, val2, "i64.add")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_sub(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.sub")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.sub")?.get_i64()?;
        let val = self.builder.build_int_sub(val1, val2, "i64.sub")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_mul(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.mul")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.mul")?.get_i64()?;
        let val = self.builder.build_int_mul(val1, val2, "i64.mul")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_div_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.div_s")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.div_s")?.get_i64()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i64_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let lhs_is_min = self.builder.build_int_compare(
            IntPredicate::EQ,
            val1,
            self.ctx.i64_type().const_int(i64::MIN as u64, false),
            "is_i64_min",
        )?;
        let rhs_is_minus_one = self.builder.build_int_compare(
            IntPredicate::EQ,
            val2,
            self.ctx.i64_type().const_int((-1i64) as u64, false),
            "is_minus_one",
        )?;
        let will_overflow = self
            .builder
            .build_and(lhs_is_min, rhs_is_minus_one, "int_overflow")?;
        self.trap_if(will_overflow, TrapEnum::IntegerOverflow)?;
        let val = self.builder.build_int_signed_div(val1, val2, "i64.div_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_div_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.div_u")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.div_u")?.get_i64()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i64_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let val = self
            .builder
            .build_int_unsigned_div(val1, val2, "i64.div_u")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_rem_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.rem_s")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.rem_s")?.get_i64()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i64_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let rhs_is_minus_one = self.builder.build_int_compare(
            IntPredicate::EQ,
            val2,
            self.ctx.i64_type().const_int((-1i64) as u64, false),
            "is_minus_one",
        )?;
        let current_block = self.last_block();
        let normal_block = self
            .ctx
            .insert_basic_block_after(current_block, "rem_s_normal");
        let then_name = format!("b{}{}", self.block_depth(), self.last_frame_name());
        let then_block = self.ctx.insert_basic_block_after(normal_block, &then_name);
        self.builder
            .build_conditional_branch(rhs_is_minus_one, then_block, normal_block)?;
        self.builder.position_at_end(normal_block);
        let val = self.builder.build_int_signed_rem(val1, val2, "i64.rem_s")?;
        self.builder.build_unconditional_branch(then_block)?;
        self.append_basic_block(0, then_block);
        self.builder.position_at_end(then_block);
        let phi = self
            .builder
            .build_phi(self.ctx.i64_type(), "i64.rem_s.final")?;
        phi.add_incoming(&[
            (&self.ctx.i64_type().const_zero(), current_block),
            (&val, normal_block),
        ]);
        self.frame_push(FrameValue::I32(phi.as_basic_value().into_int_value()));
        Ok(())
    }

    fn visit_i64_rem_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.rem_u")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.rem_u")?.get_i64()?;
        if self.vmctx.check_divided_by_zero {
            let devided_by_zero = self.builder.build_int_compare(
                IntPredicate::EQ,
                val2,
                self.ctx.i64_type().const_int(0, false),
                "devided_by_zero",
            )?;
            self.trap_if(devided_by_zero, TrapEnum::IntegerDivisionByZero)?;
        }
        let val = self
            .builder
            .build_int_unsigned_rem(val1, val2, "i64.rem_u")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_and(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.and")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.and")?.get_i64()?;
        let val = self.builder.build_and(val1, val2, "i64.and")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_or(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.or")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.or")?.get_i64()?;
        let val = self.builder.build_or(val1, val2, "i64.or")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_xor(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.xor")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.xor")?.get_i64()?;
        let val = self.builder.build_xor(val1, val2, "i64.xor")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_shl(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.shl")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.shl")?.get_i64()?;
        let val = self.builder.build_left_shift(val1, val2, "i64.shl")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_shr_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.shr_s")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.shr_s")?.get_i64()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, true, "i64.shr_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_shr_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("i64.shr_u")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.shr_u")?.get_i64()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, false, "i64.shr_u")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_rotl(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let left = self.frame_pop().context("i64.rotl")?.get_i64()?;
        let val = self.frame_pop().context("i64.rotl")?.get_i64()?;
        let const64 = self.ctx.i64_type().const_int(64, false);
        let right = self
            .builder
            .build_int_sub(const64, left, "i64.rotl.right")?; // 64 - left
        let hi = self.builder.build_left_shift(val, left, "i64.rotl.hi")?; // val << left
        let lo = self
            .builder
            .build_right_shift(val, right, false, "i64.rotl.lo")?; // val >> (64 - left)
        let val = self.builder.build_or(hi, lo, "i64.rotl")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_rotr(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let right = self.frame_pop().context("i64.rotr")?.get_i64()?;
        let val = self.frame_pop().context("i64.rotr")?.get_i64()?;
        let const32 = self.ctx.i64_type().const_int(64, false);
        let left = self
            .builder
            .build_int_sub(const32, right, "i64.rotr.right")?; // 64 - right
        let hi = self.builder.build_left_shift(val, right, "i64.rotr.hi")?; // val << right
        let lo = self
            .builder
            .build_right_shift(val, left, false, "i64.rotr.lo")?; // val >> (64 - right)
        let val = self.builder.build_or(hi, lo, "i64.rotr")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_f32_abs(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.abs")?.get_f32()?;
        let fabs = Intrinsic::find("llvm.fabs").context("llvm.fabs")?;
        let fabs = fabs
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.fabs.f32")?;
        let val = self.builder.build_call(fabs, &[val.into()], "f32.abs")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_neg(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.neg")?.get_f32()?;
        let val = self.builder.build_float_neg(val, "f32.neg")?;
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_ceil(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.ceil")?.get_f32()?;
        let ceil = Intrinsic::find("llvm.ceil").context("llvm.ceil")?;
        let ceil = ceil
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.ceil.f32")?;
        let val = self.builder.build_call(ceil, &[val.into()], "f32.ceil")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_floor(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.floor")?.get_f32()?;
        let floor = Intrinsic::find("llvm.floor").context("llvm.floor.f32")?;
        let floor = floor
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.floor.f32")?;
        let val = self.builder.build_call(floor, &[val.into()], "f32.floor")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_trunc(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.trunc")?.get_f32()?;
        let trunc = Intrinsic::find("llvm.trunc").context("llvm.trunc.f32")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.trunc.f32")?;
        let val = self.builder.build_call(trunc, &[val.into()], "f32.trunc")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_nearest(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.nearest")?.get_f32()?;
        let rint = Intrinsic::find("llvm.rint").context("llvm.rint.f32")?;
        let rint = rint
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.rint.f32")?;
        let val = self
            .builder
            .build_call(rint, &[val.into()], "f32.nearest")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_sqrt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.sqrt")?.get_f32()?;
        let sqrt = Intrinsic::find("llvm.sqrt").context("llvm.sqrt.f32")?;
        let sqrt = sqrt
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.sqrt.f32")?;
        let val = self.builder.build_call(sqrt, &[val.into()], "f32.sqrt")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_add(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f32.add.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.add.lhs")?.get_f32()?;
        let val = self.builder.build_float_add(val1, val2, "f32.add")?;
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_sub(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f32.sub.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.sub.lhs")?.get_f32()?;
        let val = self.builder.build_float_sub(val1, val2, "f32.sub")?;
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_mul(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f32.mul.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.mul.lhs")?.get_f32()?;
        let val = self.builder.build_float_mul(val1, val2, "f32.mul")?;
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_div(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f32.div.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.div.lhs")?.get_f32()?;
        let val = self.builder.build_float_div(val1, val2, "f32.div")?;
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_min(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f32.min.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.min.lhs")?.get_f32()?;
        let min = Intrinsic::find("llvm.minnum").context("llvm.minnum")?;
        let min = min
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.minnum.f32")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f32.min")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_max(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f32.max.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.max.lhs")?.get_f32()?;
        let max = Intrinsic::find("llvm.maxnum").context("llvm.maxnum")?;
        let max = max
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.maxnum.f32")?;
        let val = self
            .builder
            .build_call(max, &[val1.into(), val2.into()], "f32.max")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_copysign(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let sign = self.frame_pop().context("f32.copysign.sign")?.get_f32()?;
        let val = self.frame_pop().context("f32.copysign.val")?.get_f32()?;
        let copysign = Intrinsic::find("llvm.copysign").context("llvm.copysign")?;
        let copysign = copysign
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.copysign.f32")?;
        let val = self
            .builder
            .build_call(copysign, &[val.into(), sign.into()], "f32.copysign")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f64_abs(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.abs")?.get_f64()?;
        let fabs = Intrinsic::find("llvm.fabs").context("llvm.fabs.f64")?;
        let fabs = fabs
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.fabs.f64")?;
        let val = self.builder.build_call(fabs, &[val.into()], "f64.abs")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_neg(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.neg")?.get_f64()?;
        let val = self.builder.build_float_neg(val, "f64.neg")?;
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_ceil(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.ceil")?.get_f64()?;
        let ceil = Intrinsic::find("llvm.ceil").context("llvm.ceil.f64")?;
        let ceil = ceil
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.ceil.f64")?;
        let val = self.builder.build_call(ceil, &[val.into()], "f64.ceil")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_floor(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.floor")?.get_f64()?;
        let floor = Intrinsic::find("llvm.floor").context("llvm.floor.f64")?;
        let floor = floor
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.floor.f64")?;
        let val = self.builder.build_call(floor, &[val.into()], "f64.floor")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_trunc(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.trunc")?.get_f64()?;
        let trunc = Intrinsic::find("llvm.trunc").context("llvm.trunc.f64")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.trunc.f64")?;
        let val = self.builder.build_call(trunc, &[val.into()], "f64.trunc")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_nearest(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.nearest")?.get_f64()?;
        let rint = Intrinsic::find("llvm.rint").context("llvm.rint.f64")?;
        let rint = rint
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.rint.f64")?;
        let val = self
            .builder
            .build_call(rint, &[val.into()], "f64.nearest")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_sqrt(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.sqrt")?.get_f64()?;
        let sqrt = Intrinsic::find("llvm.sqrt").context("llvm.sqrt.f64")?;
        let sqrt = sqrt
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.sqrt.f64")?;
        let val = self.builder.build_call(sqrt, &[val.into()], "f64.sqrt")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_add(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f64.add.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.add.rhs")?.get_f64()?;
        let val = self.builder.build_float_add(val1, val2, "f64.add")?;
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_sub(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f64.sub.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.sub.rhs")?.get_f64()?;
        let val = self.builder.build_float_sub(val1, val2, "f64.sub")?;
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_mul(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f64.mul.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.mul.rhs")?.get_f64()?;
        let val = self.builder.build_float_mul(val1, val2, "f64.mul")?;
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_div(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f64.div.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.div.rhs")?.get_f64()?;
        let val = self.builder.build_float_div(val1, val2, "f64.div")?;
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_min(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f64.min.rhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.min.lhs")?.get_f64()?;
        let min = Intrinsic::find("llvm.minnum").context("llvm.minnum")?;
        let min = min
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.minnum.f64")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f64.min")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_max(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val2 = self.frame_pop().context("f64.max.rhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.max.lhs")?.get_f64()?;
        let max = Intrinsic::find("llvm.maxnum").context("llvm.maxnum")?;
        let max = max
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.maxnum.f64")?;
        let val = self
            .builder
            .build_call(max, &[val1.into(), val2.into()], "f64.max")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_copysign(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let sign = self.frame_pop().context("f64.copysign.sign")?.get_f64()?;
        let val = self.frame_pop().context("f64.copysign.val")?.get_f64()?;
        let copysign = Intrinsic::find("llvm.copysign").context("llvm.copysign")?;
        let copysign = copysign
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.copysign.f64")?;
        let val = self
            .builder
            .build_call(copysign, &[val.into(), sign.into()], "f64.copysign")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_i32_wrap_i64(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.wrap_i64")?.get_i64()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i32_type(), "i32.wrap_i64")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // spec: This operator is partial. It is not defined for NaNs, infinities,
    // or values for which the result is out of range. In that cases, the result is
    // undefined llvm: If the value cannot fit in ty2, the result is a poison
    // value. https://github.com/WebAssembly/nontrapping-float-to-int-conversions/blob/main/proposals/nontrapping-float-to-int-conversion/Overview.md
    // FIXME: trap on overflow or NaN?
    fn visit_i32_trunc_f32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_f32_s")?.get_f32()?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i32_type(), "i32.trunc_f32_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i32_trunc_f32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_f32_u")?.get_f32()?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i32_type(),
            "i32.trunc_f32_u",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i32_trunc_f64_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_f64_s")?.get_f64()?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i32_type(), "i32.trunc_f64_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i32_trunc_f64_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_f64_u")?.get_f64()?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i32_type(),
            "i32.trunc_f64_u",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_extend_i32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.extend_i32_s")?.get_i32()?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i64_type(), "i64.extend_i32_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_extend_i32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.extend_i32_u")?.get_i32()?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i64_type(), "i64.extend_i32_u")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i64_trunc_f32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_f32_s")?.get_f32()?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i64_type(), "i64.trunc_f32_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i64_trunc_f32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_f32_u")?.get_f32()?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i64_type(),
            "i64.trunc_f32_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i64_trunc_f64_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_f64_s")?.get_f64()?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i64_type(), "i64.trunc_f64_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // FIXME: trap on overflow or NaN?
    fn visit_i64_trunc_f64_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_f64_u")?.get_f64()?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i64_type(),
            "i64.trunc_f64_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_f32_convert_i32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.convert_i32_s")?.get_i32()?;
        let float = self.builder.build_signed_int_to_float(
            val,
            self.ctx.f32_type(),
            "f32.convert_i32_u",
        )?;
        self.frame_push(FrameValue::F32(float));
        Ok(())
    }

    fn visit_f32_convert_i32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.convert_i32_u")?.get_i32()?;
        let float = self.builder.build_unsigned_int_to_float(
            val,
            self.ctx.f32_type(),
            "f32.convert_i32_u",
        )?;
        self.frame_push(FrameValue::F32(float));
        Ok(())
    }

    fn visit_f32_convert_i64_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.convert_i64_s")?.get_i64()?;
        let float = self.builder.build_signed_int_to_float(
            val,
            self.ctx.f32_type(),
            "f32.convert_i64_s",
        )?;
        self.frame_push(FrameValue::F32(float));
        Ok(())
    }

    fn visit_f32_convert_i64_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.convert_i64_u")?.get_i64()?;
        let float = self.builder.build_unsigned_int_to_float(
            val,
            self.ctx.f32_type(),
            "f32.convert_i64_s",
        )?;
        self.frame_push(FrameValue::F32(float));
        Ok(())
    }

    fn visit_f32_demote_f64(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.demote_f64")?.get_f64()?;
        let float = self
            .builder
            .build_float_trunc(val, self.ctx.f32_type(), "f32.demote_f64")?;
        self.frame_push(FrameValue::F32(float));
        Ok(())
    }

    fn visit_f64_convert_i32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.convert_i32_s")?.get_i32()?;
        let float = self.builder.build_signed_int_to_float(
            val,
            self.ctx.f64_type(),
            "f64.convert_i32_u",
        )?;
        self.frame_push(FrameValue::F64(float));
        Ok(())
    }

    fn visit_f64_convert_i32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.convert_i32_u")?.get_i32()?;
        let float = self.builder.build_unsigned_int_to_float(
            val,
            self.ctx.f64_type(),
            "f64.convert_i32_u",
        )?;
        self.frame_push(FrameValue::F64(float));
        Ok(())
    }

    fn visit_f64_convert_i64_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.convert_i64_s")?.get_i64()?;
        let float = self.builder.build_signed_int_to_float(
            val,
            self.ctx.f64_type(),
            "f64.convert_i64_s",
        )?;
        self.frame_push(FrameValue::F64(float));
        Ok(())
    }

    fn visit_f64_convert_i64_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.convert_i64_u")?.get_i64()?;
        let float = self.builder.build_unsigned_int_to_float(
            val,
            self.ctx.f64_type(),
            "f64.convert_i64_s",
        )?;
        self.frame_push(FrameValue::F64(float));
        Ok(())
    }

    fn visit_f64_promote_f32(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.promote_f32")?.get_f32()?;
        let float = self
            .builder
            .build_float_ext(val, self.ctx.f64_type(), "f64.promote_f32")?;
        self.frame_push(FrameValue::F64(float));
        Ok(())
    }

    fn visit_i32_reinterpret_f32(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.reinterpret_f32")?.get_f32()?;
        let val = self
            .builder
            .build_bitcast(val, self.ctx.i32_type(), "i32.reinterpret_f32")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_i64_reinterpret_f64(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.reinterpret_f64")?.get_f64()?;
        let val = self
            .builder
            .build_bitcast(val, self.ctx.i64_type(), "i64.reinterpret_f64")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    fn visit_f32_reinterpret_i32(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f32.reinterpret_i32")?.get_i32()?;
        let val = self
            .builder
            .build_bitcast(val, self.ctx.f32_type(), "f32.reinterpret_i32")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f64_reinterpret_i64(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("f64.reinterpret_i64")?.get_i64()?;
        let val = self
            .builder
            .build_bitcast(val, self.ctx.f64_type(), "f64.reinterpret_i64")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    // wasm 2.0 sign-extension-ops
    fn visit_i32_extend8_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.extend8_s")?.get_i32()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i8_type(), "i32toi8")?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i32_type(), "i32.extend8_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // wasm 2.0 sign-extension-ops
    fn visit_i32_extend16_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.extend16_s")?.get_i32()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i16_type(), "i32toi16")?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i32_type(), "i32.extend16_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // wasm 2.0 sign-extension-ops
    fn visit_i64_extend8_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.extend8_s")?.get_i64()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i8_type(), "i64toi8")?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i64_type(), "i64.extend8_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // wasm 2.0 sign-extension-ops
    fn visit_i64_extend16_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.extend16_s")?.get_i64()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i16_type(), "i64toi16")?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i64_type(), "i64.extend16_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // wasm 2.0 sign-extension-ops
    fn visit_i64_extend32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.extend32_s")?.get_i64()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i32_type(), "i64toi32")?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i64_type(), "i64.extend32_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i31_new(&mut self) -> Self::Output {
        todo!("unimplemented phase 3 proposal: gc")
    }

    fn visit_i31_get_s(&mut self) -> Self::Output {
        todo!("unimplemented phase 3 proposal: gc")
    }

    fn visit_i31_get_u(&mut self) -> Self::Output {
        todo!("unimplemented phase 3 proposal: gc")
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    // spec: Instead of trapping on positive or negative overflow, they return the
    // maximum or minimum integer value, respectively, and do not trap. (This
    // behavior is also referred to as "saturating".) Instead of trapping on
    // NaN, they return 0 and do not trap. llvm: If the argument is any NaN,
    // zero is returned. If the argument is smaller than the smallest
    // representable signed integer of the result type (this includes negative
    // infinity), the smallest representable signed integer is returned.
    // If the argument is larger than the largest representable signed integer of
    // the result type (this includes positive infinity), the largest
    // representable signed integer is returned.
    fn visit_i32_trunc_sat_f32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_sat_f32_s")?.get_f32()?;
        let trunc = Intrinsic::find("llvm.fptosi.sat").context("llvm.fptosi.sat.i32.f32")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i32_type()),
                    BasicTypeEnum::FloatType(self.ctx.f32_type()),
                ],
            )
            .context("llvm.fptosi.sat.i32.f32")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i32.trunc_sat_f32_s")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i32_trunc_sat_f32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_sat_f32_u")?.get_f32()?;
        let trunc = Intrinsic::find("llvm.fptoui.sat").context("llvm.fptoui.sat.i32.f32")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i32_type()),
                    BasicTypeEnum::FloatType(self.ctx.f32_type()),
                ],
            )
            .context("llvm.fptoui.sat.i32.f32")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i32.trunc_sat_f32_u")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i32_trunc_sat_f64_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_sat_f64_s")?.get_f64()?;
        let trunc = Intrinsic::find("llvm.fptosi.sat").context("llvm.fptosi.sat.i32.f64")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i32_type()),
                    BasicTypeEnum::FloatType(self.ctx.f64_type()),
                ],
            )
            .context("llvm.fptosi.sat.i32.f64")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i32.trunc_sat_f64_s")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i32_trunc_sat_f64_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i32.trunc_sat_f64_u")?.get_f64()?;
        let trunc = Intrinsic::find("llvm.fptoui.sat").context("llvm.fptoui.sat.i32.f64")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i32_type()),
                    BasicTypeEnum::FloatType(self.ctx.f64_type()),
                ],
            )
            .context("llvm.fptoui.sat.i32.f64")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i32.trunc_sat_f64_u")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i64_trunc_sat_f32_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_sat_f32_s")?.get_f32()?;
        let trunc = Intrinsic::find("llvm.fptosi.sat").context("llvm.fptosi.sat.i64.f32")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i64_type()),
                    BasicTypeEnum::FloatType(self.ctx.f32_type()),
                ],
            )
            .context("llvm.fptosi.sat.i64.f32")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i64.trunc_sat_f32_s")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i64_trunc_sat_f32_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_sat_f32_u")?.get_f32()?;
        let trunc = Intrinsic::find("llvm.fptoui.sat").context("llvm.fptoui.sat.i64.f32")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i64_type()),
                    BasicTypeEnum::FloatType(self.ctx.f32_type()),
                ],
            )
            .context("llvm.fptoui.sat.i64.f32")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i64.trunc_sat_f32_u")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i64_trunc_sat_f64_s(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_sat_f64_s")?.get_f64()?;
        let trunc = Intrinsic::find("llvm.fptosi.sat").context("llvm.fptosi.sat.i64.f64")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i64_type()),
                    BasicTypeEnum::FloatType(self.ctx.f64_type()),
                ],
            )
            .context("llvm.fptosi.sat.i64.f64")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i64.trunc_sat_f64_s")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    // wasm 2.0 nontrapping-float-to-int-conversions
    fn visit_i64_trunc_sat_f64_u(&mut self) -> Self::Output {
        ignore_unreachable_code!(self);
        let val = self.frame_pop().context("i64.trunc_sat_f64_u")?.get_f64()?;
        let trunc = Intrinsic::find("llvm.fptoui.sat").context("llvm.fptoui.sat.i64.f64")?;
        let trunc = trunc
            .get_declaration(
                &self.module,
                &[
                    BasicTypeEnum::IntType(self.ctx.i64_type()),
                    BasicTypeEnum::FloatType(self.ctx.f64_type()),
                ],
            )
            .context("llvm.fptoui.sat.i64.f64")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "i64.trunc_sat_f64_u")?;
        let val = val.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    // 2.4.7. Memory Instructions

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_memory_init(&mut self, data_index: u32, mem: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_data_drop(&mut self, data_index: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_memory_copy(&mut self, dst_mem: u32, src_mem: u32) -> Self::Output {
        ignore_unreachable_code!(self);
        let size = self.frame_pop().context("memory.copy.size")?.get_i32()?;
        let src = self.frame_pop().context("memory.src")?.get_i32()?;
        let dst = self.frame_pop().context("memory.copy.dst")?.get_i32()?;
        let base = self.get_memory_base()?;
        let size64 =
            self.builder
                .build_int_z_extend(size, self.ctx.i64_type(), "memory.copy.size64")?;
        let src64 =
            self.builder
                .build_int_z_extend(src, self.ctx.i64_type(), "memory.copy.src64")?;
        let dst64 =
            self.builder
                .build_int_z_extend(dst, self.ctx.i64_type(), "memory.copy.dst64")?;
        // check
        if self.vmctx.memory_mode == MemoryMode::Branch {
            let memory_size = self.get_memory_size64()?;
            let src_end = self
                .builder
                .build_int_add(src64, size64, "memory.copy.src_end")?;
            let src_outofbound = self.builder.build_int_compare(
                IntPredicate::UGT,
                src_end,
                memory_size,
                "memory.copy.memory_outofbount_src",
            )?;
            self.trap_if(src_outofbound, TrapEnum::MemoryOutOfBounds)?;
            let dst_end = self
                .builder
                .build_int_add(dst64, size64, "memory.copy.dst_end")?;
            let outofbound = self.builder.build_int_compare(
                IntPredicate::UGT,
                dst_end,
                memory_size,
                "memory.copy.memory_outofbound_dst",
            )?;
            self.trap_if(outofbound, TrapEnum::MemoryOutOfBounds)?;
        }
        let src_ptr = unsafe {
            self.builder
                .build_gep(self.ctx.i8_type(), base, &[src64], "memory.copy.src")?
        };
        let dst_ptr = unsafe {
            self.builder
                .build_gep(self.ctx.i8_type(), base, &[dst64], "memory.copy.dst")?
        };
        self.builder.build_memcpy(dst_ptr, 1, src_ptr, 1, size)?;
        Ok(())
    }

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_memory_fill(&mut self, mem: u32) -> Self::Output {
        ensure!(mem == 0, "multi memory is not supported");
        ignore_unreachable_code!(self);
        let size = self.frame_pop().context("memory.fill")?.get_i32()?;
        let val = self.frame_pop().context("memory.fill")?.get_i32()?;
        let dest = self.frame_pop().context("memory.fill")?.get_i32()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i8_type(), "memory.fill.val")?;
        let size64 =
            self.builder
                .build_int_z_extend(size, self.ctx.i64_type(), "memory.copy.size64")?;
        let dst64 =
            self.builder
                .build_int_z_extend(dest, self.ctx.i64_type(), "memory.fill.dest64")?;
        let base = self.get_memory_base()?;
        if self.vmctx.memory_mode == MemoryMode::Branch {
            let memory_size = self.get_memory_size64()?;
            let dst_end = self.builder.build_int_add(dst64, size64, "memory.fill.end")?;
            let outofbound = self.builder.build_int_compare(
                IntPredicate::UGT,
                dst_end,
                memory_size,
                "memory_outofbound",
            )?;
            self.trap_if(outofbound, TrapEnum::MemoryOutOfBounds)?;
        }
        let dest = unsafe {
            self.builder
                .build_gep(self.ctx.i8_type(), base, &[dst64], "memory.fill.dst")?
        };
        let func = self.builder.build_memset(dest, 1, val, size)?;
        Ok(())
    }

    // 2.4.6. Table Instructions

    // wasm 2.0 bulk-memory-operations.
    fn visit_table_init(&mut self, elem_index: u32, table: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 bulk-memory-operations.
    fn visit_elem_drop(&mut self, elem_index: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 bulk-memory-operations.
    fn visit_table_copy(&mut self, dst_table: u32, src_table: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 reference-types
    fn visit_table_fill(&mut self, table: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 reference-types
    fn visit_table_get(&mut self, table: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 reference-types
    fn visit_table_set(&mut self, table: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 reference-types
    fn visit_table_grow(&mut self, table: u32) -> Self::Output {
        todo!()
    }

    // wasm 2.0 reference-types
    fn visit_table_size(&mut self, table: u32) -> Self::Output {
        todo!()
    }

    fn visit_memory_discard(&mut self, mem: u32) -> Self::Output {
        todo!("unimplemented phase 1 proposal: memory-control")
    }

    fn visit_call_ref(&mut self, hty: u32) -> Self::Output {
        todo!("unimplemented stage 3 proposal: function-references")
    }

    fn visit_return_call_ref(&mut self, hty: u32) -> Self::Output {
        todo!("unimplemented stage 3 proposal: function-references")
    }

    fn visit_ref_as_non_null(&mut self) -> Self::Output {
        todo!("unimplemented stage 3 proposal: function-references")
    }

    fn visit_br_on_null(&mut self, relative_depth: u32) -> Self::Output {
        todo!("unimplemented stage 3 proposal: function-references")
    }

    fn visit_br_on_non_null(&mut self, relative_depth: u32) -> Self::Output {
        todo!("unimplemented stage 3 proposal: function-references")
    }
}
