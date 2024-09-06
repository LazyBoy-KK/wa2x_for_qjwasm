// Copyright (C) 2023-2024 韩朴宇.
// Copyright (C) 2023-2024 胡昀霏.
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

use driver::NanCanonMode;
pub use driver::{
    CodeGenContext, CodeGenOptions, CompileOptions, EnvOs, Format, Linkage, MemoryMode,
    ParsedCodeGenOptions, PointerWidth, VMContextMode,
};
use function::{
    BlockFrameItem, BlockInstType, BrInst, CondBranch, FrameValue, FunctionContext, RefValue,
    SwitchInst, UnreachableBlockTerminator, UnreachableCodeVisitor,
};
pub use inkwell;
use inkwell::{
    attributes::{Attribute, AttributeLoc},
    basic_block::BasicBlock,
    builder::Builder,
    context::Context as LLVMContext,
    intrinsics::Intrinsic,
    module::Module,
    types::{
        BasicMetadataTypeEnum, BasicType, BasicTypeEnum, FunctionType, IntType, PointerType,
        StructType, VectorType,
    },
    values::{
        BasicMetadataValueEnum, BasicValue, BasicValueEnum, FloatMathValue, FloatValue,
        FunctionValue, IntValue, MetadataValue, PointerValue, VectorValue,
    },
    AddressSpace, AtomicOrdering, AtomicRMWBinOp, FloatPredicate, IntPredicate,
};
pub use llvm_sys;
use module::*;
use wasmparser::{
    BlockType, BrTable, DataKind, ElementKind, Export, ExternalKind, FuncType,
    Global, GlobalType, HeapType, Ieee32, Ieee64, LocalsReader, MemArg, MemoryType, Operator,
    OperatorsReader, Ordering, RefType, Table, TableType, ValType, VisitOperator,
};

#[derive(Debug, Default)]
pub struct Builtin<'ctx> {
    /// fn wa2x_trap(vmctx: *mut VMContext, reason: i32) -> !
    trap: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_type_check(vmctx: *const VMContext, type_index: i32, func: *const FuncRef)
    type_check: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_memory_init(vmctx: *mut VMContext, data_index: u32, len: u32, src_offset: u32, dst_offset: u32)
    memory_init: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_data_drop(vmctx: *mut VMContext, data_index: u32)
    data_drop: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_memory_grow(vmctx: *mut VMContext, size: u32) -> i32
    memory_grow: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_table_init(vmctx: *mut VMContext, elem_index: u32, table: u32, len: u32, src_offset: u32, dst_offset: u32)
    table_init: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_elem_drop(vmctx: *mut VMContext, elem_index: u32)
    elem_drop: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_table_grow(vmctx: *mut VMContext, table: u32, size: u32, init: *const c_void) -> i32
    table_grow: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_atomic_notify(vmctx: *mut VMContext, addr: *const u32, count: u32) -> u32
    atomic_notify: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_atomic_wait32(vmctx: *mut VMContext, addr: *const u32, expected: u32, timeout: i64) -> u32
    atomic_wait32: OnceCell<FunctionValue<'ctx>>,
    /// fn wa2x_atomic_wait64(vmctx: *mut VMContext, addr: *const u64, expected: u64, timeout: i64) -> u32
    atomic_wait64: OnceCell<FunctionValue<'ctx>>,
}

#[derive(Debug, Default)]
pub struct Metadata<'ctx> {
    branch_weights_0_1: OnceCell<MetadataValue<'ctx>>,
    branch_weights_1_0: OnceCell<MetadataValue<'ctx>>,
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
    /// unaligned atomic
    HeapMisaligned = 7,
    IntegerOverflow = 8,
    IntegerDivisionByZero = 9,
    BadConversionToInteger = 10,
    // null reference
    NullReference = 11,
}

#[derive(Debug)]
/// the index of VMContext struct
struct VMContext<'ctx> {
    memory: Option<AOTMemory>,
    globals: Vec<AOTGlobal<'ctx>>,
    import_funcs: Vec<ImportFunc<'ctx>>,
    start_func: Option<u32>,
    tables: Vec<AOTTable>,
    /// Map func.ref index to (table index, item index)
    funcref_maps: HashMap<u32, (u32, u32)>,
    elems: Vec<AOTElem<'ctx>>,
    datas: Vec<AOTData<'ctx>>,
    datas_count: u32,
    dropmaps_index: VmctxOffset,
    ty: StructType<'ctx>,
    funcref: StructType<'ctx>,
    /// * export: `unsafe extern "C-unwind" fn(*mut VMFuncRef, *mut ValRaw)`
    /// * import: `unsafe extern "C-unwind" fn(*mut VMArrayCallContext, *mut ValRaw)`
    array_call_trampoline_ty: FunctionType<'ctx>,
    array_call_context: StructType<'ctx>,
    cgopt: ParsedCodeGenOptions,
}

impl<'ctx> VMContext<'ctx> {
    fn new(ctx: &'ctx LLVMContext, cgopt: ParsedCodeGenOptions) -> Self {
        let ptr_ty = ctx.ptr_type(AddressSpace::default());
        let array_call_trampoline_ty = ctx
            .void_type()
            .fn_type(&[ptr_ty.into(), ptr_ty.into()], false);
        VMContext {
            memory: None,
            globals: vec![],
            import_funcs: vec![],
            start_func: None,
            tables: vec![],
            funcref_maps: HashMap::new(),
            elems: vec![],
            datas: vec![],
            datas_count: 0,
            dropmaps_index: VmctxOffset::undef(),
            ty: ctx.opaque_struct_type("VMContext"),
            funcref: ctx.opaque_struct_type("VMFuncRef"),
            array_call_trampoline_ty,
            array_call_context: ctx.opaque_struct_type("VMArrayCallContext"),
            cgopt,
        }
    }
}

pub struct ModuleContext<'ctx> {
    pub(crate) ctx: &'ctx LLVMContext,
    pub module: Module<'ctx>,
    pub(crate) builder: Builder<'ctx>,
    pub(crate) types: TypeMaps,
    pub(crate) funcs: Vec<FunctionContext<'ctx>>,
    pub(crate) vmctx: VMContext<'ctx>,
    pub(crate) current: usize,
    pub(crate) builtins: Builtin<'ctx>,
    pub(crate) metadatas: Metadata<'ctx>,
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

    pub fn get_block(&self, depth: u32) -> Result<BasicBlock<'ctx>> {
        self.current().get_block(depth)
    }

    pub fn last_block(&self) -> BasicBlock<'ctx> {
        self.current().last_block()
    }

    pub fn last_frame_name(&self) -> &'static str {
        self.current().last_frame_name()
    }

    pub fn append_basic_block_to_frame(&mut self, block: BasicBlock<'ctx>) {
        self.current_mut().append_basic_block_to_frame(block)
    }
}

impl<'ctx> ModuleContext<'ctx> {
    fn new(ctx: &'ctx LLVMContext, opt: ParsedCodeGenOptions, module_name: String) -> Self {
        let module = ctx.create_module(&module_name);
        let builder = ctx.create_builder();
        if !opt.enable_fastfp {
            utils::builder_set_fp_constrained(&builder);
        }
        let vmctx = VMContext::new(ctx, opt);
        Self {
            ctx,
            module,
            builder,
            types: TypeMaps::new(),
            funcs: vec![],
            vmctx,
            current: 0,
            builtins: Builtin::default(),
            metadatas: Metadata::default(),
        }
    }

    fn map_wasm_type(&self, wasm_type: ValType) -> BasicTypeEnum<'ctx> {
        use ValType::*;
        match wasm_type {
            I32 => self.ctx.i32_type().into(),
            I64 => self.ctx.i64_type().into(),
            F32 => self.ctx.f32_type().into(),
            F64 => self.ctx.f64_type().into(),
            V128 => self.ctx.i64_type().vec_type(2).into(),
            Ref(_) => self.ctx.ptr_type(AddressSpace::default()).into(),
        }
    }

    fn import_function_linkage(&self, module: &'ctx str) -> Linkage {
        let is_wasi = module == "wasi_snapshot_preview1";
        if let Some(linkage) = self.vmctx.cgopt.force_linkage {
            return linkage;
        }
        if self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam {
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
        assert_eq!(self.vmctx.cgopt.vmctx_mode, VMContextMode::FirstParam);

        let func = self.module.add_function(
            &format!("wa2xatow{}", index),
            self.vmctx.array_call_trampoline_ty,
            Some(inkwell::module::Linkage::External),
        );
        self.apply_function_attrs(func);

        let block = self.ctx.append_basic_block(func, "entry");
        self.builder.position_at_end(block);

        let vm_func_ref = func.get_nth_param(0).unwrap().into_pointer_value();
        let value_array = func.get_nth_param(1).unwrap().into_pointer_value();

        let vmctx_ptr = self.builder.build_struct_gep(
            self.vmctx.funcref,
            vm_func_ref,
            VMFUNCREF_VMCTX,
            "vmctx.ptr",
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

        let mut args_len = ty.params().len() + 1;
        if ty.results().len() > 1 {
            args_len += 1;
        }
        let mut args = Vec::with_capacity(args_len);
        args.push(vmctx.into());
        let func_ty = self.map_func_ty_to_llvm(ty);
        let mut offset = 0;
        for param_ty in ty.params() {
            let value_ptr = unsafe {
                self.builder.build_gep(
                    self.ctx.i64_type(),
                    value_array,
                    &[self.ctx.i32_type().const_int(offset as u64, false)],
                    &format!("param{}.ptr", offset),
                )?
            };
            let llvmty = self.map_wasm_type(*param_ty);
            let value = self
                .builder
                .build_load(llvmty, value_ptr, &format!("param{}", offset))?
                .into();
            block
                .get_last_instruction()
                .unwrap()
                .set_alignment(8)
                .unwrap();
            args.push(value);
            offset += param_ty.size();
        }

        if ty.results().len() > 1 {
            let second_result_ptr = unsafe {
                self.builder.build_gep(
                    self.ctx.i64_type(),
                    value_array,
                    &[self
                        .ctx
                        .i32_type()
                        .const_int(ty.results()[0].size() as u64, false)],
                    "ret_ptr",
                )
            }?;
            args.push(second_result_ptr.into());
        }

        let call =
            self.builder
                .build_indirect_call(func_ty, native_call, &args, "trampoline_call")?;
        if !ty.results().is_empty() {
            let val = call.try_as_basic_value().expect_left("non void func");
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
        assert_eq!(self.vmctx.cgopt.vmctx_mode, VMContextMode::FirstParam);

        let func_ty = self.map_func_ty_to_llvm(ty);
        let func = self.module.add_function(
            &format!("wa2xwtoa{}", index),
            func_ty,
            Some(inkwell::module::Linkage::External),
        );
        self.apply_function_attrs(func);

        let block = self.ctx.append_basic_block(func, "entry");
        self.builder.position_at_end(block);

        let vmctx = func.get_nth_param(0).unwrap().into_pointer_value();

        let params_len: usize = ty.params().iter().map(|t| t.size()).sum();
        let results_len = ty.results().iter().map(|t| t.size()).sum();
        let array_size = params_len.max(results_len);
        let value_array = self.builder.build_array_alloca(
            self.ctx.i64_type(),
            self.ctx.i32_type().const_int(array_size as u64, false),
            "params_array",
        )?;

        let mut offset = 0;
        for (param, param_ty) in func
            .get_params()
            .into_iter()
            .skip(1)
            .take(ty.params().len())
            .zip(ty.params())
        {
            let value_ptr = unsafe {
                self.builder.build_gep(
                    self.ctx.i64_type(),
                    value_array,
                    &[self.ctx.i32_type().const_int(offset as u64, false)],
                    &format!("param{}.ptr", offset),
                )?
            };
            self.builder.build_store(value_ptr, param)?;
            offset += param_ty.size();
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
        self.builder.build_indirect_call(
            self.vmctx.array_call_trampoline_ty,
            runtime_trampoline,
            &args,
            "trampoline_call",
        )?;

        if !ty.results().is_empty() {
            if ty.results().len() > 1 {
                let result_ptr = func.get_last_param().unwrap().into_pointer_value();
                // FIXME: don't hardcode this limit
                if ty.results().len() <= 4 {
                    // use load/store
                    let mut src_offset = ty.results()[0].size();
                    let mut dst_offset = 0;
                    for ty in ty.results().iter().skip(1) {
                        let src_ptr = unsafe {
                            self.builder.build_gep(
                                self.ctx.i64_type(),
                                value_array,
                                &[self.ctx.i32_type().const_int(src_offset as u64, false)],
                                &format!("result{}.src.ptr", src_offset),
                            )?
                        };
                        let val = self.builder.build_load(
                            self.map_wasm_type(*ty),
                            src_ptr,
                            &format!("result{}", src_offset),
                        )?;
                        let dst_ptr = unsafe {
                            self.builder.build_gep(
                                self.ctx.i64_type(),
                                result_ptr,
                                &[self.ctx.i32_type().const_int(dst_offset as u64, false)],
                                &format!("result{}.dst.ptr", dst_offset),
                            )?
                        };
                        self.builder.build_store(dst_ptr, val)?;
                        src_offset += ty.size();
                        dst_offset += ty.size();
                    }
                } else {
                    // use memcpy
                    let src = unsafe {
                        self.builder.build_gep(
                            self.ctx.i64_type(),
                            value_array,
                            &[self
                                .ctx
                                .i32_type()
                                .const_int(ty.params()[0].size() as u64, false)],
                            "result.src.ptr",
                        )?
                    };
                    let size = results_len - 8;
                    self.builder.build_memcpy(
                        result_ptr,
                        8,
                        src,
                        8,
                        self.ctx.i32_type().const_int(size as u64, false),
                    )?;
                }
            }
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
        ty_index: u32,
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
            self.module.add_function(
                &format!("wa2x.{}.{}.plt", module, name),
                llvm_ty,
                Some(inkwell::module::Linkage::External),
            )
        };
        self.vmctx.import_funcs.push(ImportFunc {
            ty,
            linkage,
            index: VmctxOffset::undef(),
            ptr,
            ty_index: self.types.map_type(ty_index),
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
            memory_base: VmctxOffset::undef(),
            page_num: VmctxOffset::undef(),
            maximum: VmctxOffset::undef(),
            softmmu: VmctxOffset::undef(),
            vis,
        });
        Ok(())
    }

    pub(crate) fn create_import_global(&mut self, global: &GlobalType) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change global after setup vmctx"
        );
        self.vmctx.globals.push(AOTGlobal::Defined(DefinedGlobal {
            index: VmctxOffset::undef(),
            ty: global.content_type,
            mutable: global.mutable,
            init: None,
        }));
        Ok(())
    }

    pub(crate) fn create_global<'module: 'ctx>(&mut self, global: &Global<'module>) -> Result<()> {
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
                Operator::V128Const { value } if ty == ValType::V128 => Val::V128(value),
                Operator::GlobalGet { .. } | Operator::RefFunc { .. } => {
                    self.vmctx.globals.push(AOTGlobal::Defined(DefinedGlobal {
                        index: VmctxOffset::undef(), // set in finish_vmctx_setup
                        ty,
                        mutable: false,
                        init: Some(global.init_expr.clone()),
                    }));
                    return Ok(());
                }
                Operator::RefNull { hty } => Val::Null(RefType::new(true, hty).unwrap()),
                // {i32,i64}.{add,sub,mul} is valid when the extended-const proposal is enabled
                // but they can't be the first instruction of a global initializer
                _ => bail!("Invalid const expression"),
            };
            self.vmctx.globals.push(AOTGlobal::Const(val))
        } else {
            self.vmctx.globals.push(AOTGlobal::Defined(DefinedGlobal {
                index: VmctxOffset::undef(), // set in finish_vmctx_setup
                ty: global.ty.content_type,
                mutable: true,
                init: Some(global.init_expr.clone()),
            }));
        }
        Ok(())
    }

    pub(crate) fn create_import_table(&mut self, table: &TableType) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change global after setup vmctx"
        );
        ensure!(
            matches!(table.element_type, RefType::FUNCREF | RefType::EXTERNREF),
            "only funcref is supported"
        );
        self.vmctx.tables.push(AOTTable {
            index: VmctxOffset::undef(),
            len_ptr: VmctxOffset::undef(),
            import: true,
            indirect: true,
            initial: table.initial.try_into().unwrap(),
            maximum: table.maximum.map(|x| x.try_into().unwrap()),
            ty: table.element_type,
            immutable: false,
        });
        Ok(())
    }

    pub(crate) fn create_table(&mut self, table: &Table) -> Result<()> {
        ensure!(
            self.vmctx.ty.is_opaque(),
            "can't change table after setup vmctx"
        );
        ensure!(
            matches!(table.ty.element_type, RefType::FUNCREF | RefType::EXTERNREF),
            "only funcref/externref is supported"
        );
        self.vmctx.tables.push(AOTTable {
            index: VmctxOffset::undef(),
            len_ptr: VmctxOffset::undef(),
            import: false,
            indirect: false,
            initial: table.ty.initial.try_into().unwrap(),
            maximum: table.ty.maximum.map(|x| x.try_into().unwrap()),
            ty: table.ty.element_type,
            immutable: true,
        });
        Ok(())
    }

    pub fn setup_export(&mut self, export: &Export) -> Result<()> {
        let index = export.index as usize;
        match export.kind {
            ExternalKind::Func => {}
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
                // only import and mutable global is indirect
                // defined global is alaways direct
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
        self.ctx.ptr_type(AddressSpace::default())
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
            fn add(&mut self, ty: BasicTypeEnum<'ctx>) -> VmctxOffset {
                let now = self.types.len();
                self.types.push(ty);
                VmctxOffset::new(now.try_into().unwrap())
            }
        }

        // keep sync with VMFuncRef
        self.vmctx.funcref.set_body(
            &[
                ptr_ty.into(),
                ptr_ty.into(),
                i32_ty.into(),
                i32_ty.into(),
                ptr_ty.into(),
            ],
            false,
        );
        // keep sync with VMArrayCallContext
        self.vmctx
            .array_call_context
            .set_body(&[ptr_ty.into(), ptr_ty.into(), i32_ty.into()], false);

        let mut builder = StructTypeBuilder { types: vec![] };
        if let Some(mem) = &mut self.vmctx.memory {
            mem.memory_base = builder.add(ptr_ty.into());
            mem.page_num = match mem.vis {
                MemoryVisibility::Private => builder.add(i32_ty.into()),
                _ => builder.add(ptr_ty.into()),
            };
            mem.maximum = match mem.vis {
                MemoryVisibility::Private => builder.add(i32_ty.into()),
                _ => VmctxOffset::undef(),
            };
        } else {
            log::warn!("warning: memory is not exsit");
        };
        let mut globals = std::mem::take(&mut self.vmctx.globals);
        for g in &mut globals {
            match g {
                AOTGlobal::Defined(global) => {
                    global.index = if global.indirect() {
                        builder.add(ptr_ty.into())
                    } else {
                        builder.add(self.map_wasm_type(global.ty))
                    };
                }
                AOTGlobal::Const(_) => {}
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
                if table.ty == RefType::FUNCREF {
                    table.index = builder.add(self.vmctx.funcref.array_type(table.initial).into());
                } else {
                    table.index = builder.add(ptr_ty.array_type(table.initial).into());
                }
                table.len_ptr = VmctxOffset::undef();
            }
        }

        let dropmaps_len = self.vmctx.elems.len() as u32 + self.vmctx.datas_count;
        let dropmaps_size = dropmaps_len.div_ceil(8);
        self.vmctx.dropmaps_index =
            builder.add(self.ctx.i8_type().array_type(dropmaps_size).into());

        if self.vmctx.cgopt.memory_mode == MemoryMode::SoftMMU {
            if let Some(mem) = &mut self.vmctx.memory {
                let ty = match self.vmctx.cgopt.softmmu_pte_size {
                    PointerWidth::Bit32 => self.ctx.i16_type(),
                    PointerWidth::Bit64 => i64_ty,
                };
                mem.softmmu = builder.add(ty.array_type(0).into());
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

    fn apply_function_attrs(&self, func: FunctionValue) {
        utils::set_dso_local(func, true);
        if self.vmctx.cgopt.is_aarch64() || self.vmctx.cgopt.is_x86() {
            let probe_stack = self
                .ctx
                .create_string_attribute("probe-stack", "inline-asm");
            func.add_attribute(AttributeLoc::Function, probe_stack);
        }
        if !self.vmctx.cgopt.enable_fastfp {
            let strictfp = Attribute::get_named_enum_kind_id("strictfp");
            let strictfp = self.ctx.create_enum_attribute(strictfp, 0);
            func.add_attribute(AttributeLoc::Function, strictfp);
        }
        if self.vmctx.cgopt.disable_tail_call {
            let probe_stack = self
                .ctx
                .create_string_attribute("disable-tail-calls", "true");
            func.add_attribute(AttributeLoc::Function, probe_stack);
        }
        if let Some(count) = self.vmctx.cgopt.patchable_function_entry {
            let probe_stack = self
                .ctx
                .create_string_attribute("patchable-function-entry", &count.to_string());
            func.add_attribute(AttributeLoc::Function, probe_stack);
        }
        if let Some(count) = self.vmctx.cgopt.patchable_function_prefix {
            let probe_stack = self
                .ctx
                .create_string_attribute("patchable-function-prefix", &count.to_string());
            func.add_attribute(AttributeLoc::Function, probe_stack);
        }
        if self.vmctx.cgopt.enable_xray {
            let xray = self
                .ctx
                .create_string_attribute("function-instrument", "xray-always");
            func.add_attribute(AttributeLoc::Function, xray);
        }
    }

    fn create_import_func_plt(&self, impfunc: &ImportFunc<'ctx>, idx: usize) -> Result<()> {
        self.apply_function_attrs(impfunc.ptr);
        let basic_block = self.ctx.append_basic_block(impfunc.ptr, "entry");
        self.builder.position_at_end(basic_block);

        let current_vmctx = match self.vmctx.cgopt.vmctx_mode {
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
        self.apply_function_attrs(impfunc.ptr);
        let basic_block = self.ctx.append_basic_block(impfunc.ptr, "entry");
        self.builder.position_at_end(basic_block);

        let current_vmctx = match self.vmctx.cgopt.vmctx_mode {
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

        match self.vmctx.cgopt.vmctx_mode {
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
        match self.vmctx.cgopt.vmctx_mode {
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
        match self.vmctx.cgopt.vmctx_mode {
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
        index: VmctxOffset,
        name: &str,
    ) -> Result<PointerValue<'ctx>> {
        let vmctx_type = self.vmctx.ty;
        self.builder
            .build_struct_gep(vmctx_type, ptr, index.get(), name)
            .map_err(|_| anyhow!("get_vmctx index out of bound"))
    }

    fn build_get_current_vmctx(
        &self,
        index: VmctxOffset,
        name: &str,
    ) -> Result<PointerValue<'ctx>> {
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
        if ty.params().len() > 16 || ty.results().len() > 16 {
            log::warn!("warning: length of params/results > 16");
        }

        use wasmparser::ValType::*;
        let mut params = vec![];
        if self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam {
            params.push(self.ptr_ty().into())
        }
        params.extend(
            ty.params()
                .iter()
                .map(|t| BasicMetadataTypeEnum::from(self.map_wasm_type(*t))),
        );
        if ty.results().len() > 1 {
            params.push(BasicMetadataTypeEnum::PointerType(self.ptr_ty()));
        }
        match ty.results().len() {
            0 => self.ctx.void_type().fn_type(&params, false),
            _ => match ty.results()[0] {
                I32 => self.ctx.i32_type().fn_type(&params, false),
                I64 => self.ctx.i64_type().fn_type(&params, false),
                F32 => self.ctx.f32_type().fn_type(&params, false),
                F64 => self.ctx.f64_type().fn_type(&params, false),
                V128 => self.ctx.i64_type().vec_type(2).fn_type(&params, false),
                Ref(_) => self
                    .ctx
                    .ptr_type(AddressSpace::default())
                    .fn_type(&params, false),
            },
        }
    }

    fn create_next_function(&mut self, ty: TypeIndex) -> Result<()> {
        let ty = self.types[ty].clone();
        let func_ty = self.map_func_ty_to_llvm(&ty);
        let ptr = self.module.add_function(
            &format!("func{}", self.funcs.len() + self.vmctx.import_funcs.len()),
            func_ty,
            Some(inkwell::module::Linkage::External),
        );
        self.apply_function_attrs(ptr);
        let block = self.ctx.append_basic_block(ptr, "entry");
        let return_block = self.ctx.append_basic_block(ptr, "return");
        self.builder.position_at_end(return_block);
        let mut results = Vec::with_capacity(ty.results().len());
        for (i, phi_ty) in ty.results().iter().enumerate() {
            let phi = self
                .builder
                .build_phi(self.map_wasm_type(*phi_ty), &format!("result{i}"))?;
            results.push(phi)
        }
        if ty.results().len() > 1 {
            let result_ptr = ptr.get_last_param().unwrap().into_pointer_value();
            let mut offset = 0;
            for (i, ty) in ty.results().iter().enumerate().skip(1) {
                let val = results[i].as_basic_value();
                let dst_ptr = unsafe {
                    self.builder.build_gep(
                        self.ctx.i64_type(),
                        result_ptr,
                        &[self.ctx.i32_type().const_int(offset as u64, false)],
                        &format!("result{}.dst.ptr", i),
                    )?
                };
                self.builder.build_store(dst_ptr, val)?;
                offset += ty.size();
            }
        }
        if !ty.results().is_empty() {
            self.builder
                .build_return(Some(&results[0].as_basic_value()))?;
        } else {
            self.builder.build_return(None)?;
        }
        let func_ctx = FunctionContext::new(block, return_block, results, ty.clone(), ptr);
        self.funcs.push(func_ctx);
        Ok(())
    }

    fn compile_function(
        &mut self,
        locals: LocalsReader<'ctx>,
        mut ops: OperatorsReader<'ctx>,
    ) -> Result<()> {
        let block = self.last_block();
        let params_len = self.current().ty.params().len();
        self.builder.position_at_end(block);

        for (i, param) in self
            .current()
            .ptr
            .get_params()
            .into_iter()
            .skip((self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam) as usize)
            .enumerate()
            .take(params_len)
        {
            let local_var = self
                .builder
                .build_alloca(param.get_type(), &format!("local_{i}"))?;
            self.builder.build_store(local_var, param)?;
            let ty = self.current().ty.params()[i];
            self.current_mut().locals.push((local_var, ty))
        }
        let mut i = self.current().ptr.count_params() as usize
            - (self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam) as usize;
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
            let mem_base_ptr = self.build_get_current_vmctx(mem.memory_base, "memory_base_ptr")?;
            let val = self
                .builder
                .build_load(self.ptr_ty(), mem_base_ptr, "memory_base")?
                .into_pointer_value();
            self.current_mut().memory_base.set(val).unwrap();
        }
        let mut unreachable_code_visitor = UnreachableCodeVisitor::new();
        while !ops.eof() {
            if self.current().last_block_is_unreachable() {
                let op = ops.read()?;
                let state = unreachable_code_visitor.handle_operator(op)?;
                match state {
                    Some(UnreachableBlockTerminator::Else) => {
                        let else_block = self.current_mut().enter_else()?;
                        self.builder.position_at_end(else_block);
                    }
                    Some(UnreachableBlockTerminator::End) => {
                        let inst = self.current_mut().exit_block()?;
                        match inst {
                            BlockInstType::Func { .. } => {}
                            BlockInstType::Loop { .. }
                            | BlockInstType::Block { .. }
                            | BlockInstType::Else { .. } => {
                                let target = self.last_block();
                                self.builder.position_at_end(target);
                            }
                            BlockInstType::If { else_block, .. } => {
                                let target = self.last_block();
                                self.builder.position_at_end(else_block);
                                self.builder.build_unconditional_branch(target)?;
                                self.builder.position_at_end(target);
                            }
                        }
                    }
                    None => {}
                }
            } else {
                ops.visit_operator(self)??;
            }
        }
        self.current += 1;
        Ok(())
    }

    fn compile_init_function(&mut self) -> Result<()> {
        let mut params = vec![];
        if self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam {
            params.push(self.ptr_ty().into())
        }
        let ty = self.ctx.void_type().fn_type(&params, false);
        let ptr =
            self.module
                .add_function("__wa2x_init", ty, Some(inkwell::module::Linkage::External));
        self.apply_function_attrs(ptr);
        let block = self.ctx.append_basic_block(ptr, "entry");
        self.builder.position_at_end(block);
        let func_ctx = FunctionContext::new(block, block, vec![], FuncType::new([], []), ptr);
        let old_current = self.current;
        self.funcs.push(func_ctx);
        self.current = self.funcs.len() - 1;
        self.current_mut().is_init = true;

        let mut global_inits = vec![]; // workaround for borrow checker
        for (idx, global) in self.vmctx.globals.iter().enumerate() {
            let g = match global {
                AOTGlobal::Const(_) => continue,
                AOTGlobal::Defined(g) => g,
            };
            let Some(init) = &g.init else {
                continue;
            };
            global_inits.push((idx, init.clone(), g.ty));
        }
        for (idx, init, ty) in global_inits {
            let mut ops = init.get_operators_reader();
            match ty {
                ValType::Ref(r) => {}
                _ => {
                    while !ops.eof() {
                        ops.visit_operator(self)??;
                    }
                    self.visit_global_set(idx as u32)?;
                    ensure!(self.current().frames.len() == 1)
                }
            }
        }

        let mut elem_inits = vec![];
        let mut elem_declare = vec![];
        for (elem_index, elem) in self.vmctx.elems.iter().enumerate() {
            match &elem.kind {
                ElementKind::Active {
                    table_index,
                    offset_expr,
                } => {
                    let table_index = table_index.unwrap_or(0);
                    elem_inits.push((
                        elem_index as u32,
                        table_index,
                        offset_expr.clone(),
                        elem.len,
                    ))
                }
                ElementKind::Declared => {
                    elem_declare.push(elem_index as u32);
                }
                ElementKind::Passive => {}
            }
        }
        for (elem_index, table_index, init, len) in &elem_inits {
            // init_expr contains dst_offset
            let mut ops = init.get_operators_reader();
            while !ops.eof() {
                ops.visit_operator(self)??;
            }
            // src_offset is 0
            self.visit_i32_const(0)?;
            // length of elem
            self.visit_i32_const(*len as i32)?;
            self.visit_table_init(*elem_index, *table_index)?;
            ensure!(self.current().frames.len() == 1)
        }

        let mut data_inits = vec![];
        for (data_index, data) in self.vmctx.datas.iter().enumerate() {
            if let DataKind::Active {
                memory_index,
                offset_expr,
            } = &data.kind
            {
                data_inits.push((
                    data_index as u32,
                    *memory_index,
                    offset_expr.clone(),
                    data.data.len(),
                ))
            }
        }
        for (data_index, memory_index, init, len) in &data_inits {
            // init_expr contains dst_offset
            let mut ops = init.get_operators_reader();
            while !ops.eof() {
                ops.visit_operator(self)??;
            }
            // src_offset is 0
            self.visit_i32_const(0)?;
            // length of data
            self.visit_i32_const(*len as i32)?;
            self.visit_memory_init(*data_index, *memory_index)?;
            ensure!(self.current().frames.len() == 1)
        }
        for (elem_index, ..) in elem_inits {
            self.visit_elem_drop(elem_index)?;
        }
        for elem_index in elem_declare {
            self.visit_elem_drop(elem_index)?;
        }
        for (data_index, ..) in data_inits {
            self.visit_data_drop(data_index)?;
        }
        self.builder.build_return(None)?;
        self.funcs.pop();
        self.current = old_current;
        Ok(())
    }

    /// extern "C-unwind" fn wa2x_trap(vmctx: *mut VMContext, reason: i32) -> !
    pub(crate) fn build_trap(&mut self, val: TrapEnum) -> Result<()> {
        let trap = *self.builtins.trap.get_or_init(|| {
            let ty = self
                .ctx
                .void_type()
                .fn_type(&[self.ptr_ty().into(), self.ctx.i32_type().into()], false);
            let val =
                self.module
                    .add_function("wa2x_trap", ty, Some(inkwell::module::Linkage::External));
            let noreturn = Attribute::get_named_enum_kind_id("noreturn");
            let noreturn = self.ctx.create_enum_attribute(noreturn, 0);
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

    pub(crate) fn basic_value_to_frame(
        val: BasicValueEnum<'ctx>,
        ty: ValType,
    ) -> Result<FrameValue<'ctx>> {
        let val = match val {
            BasicValueEnum::IntValue(int) if ty == ValType::I32 => FrameValue::I32(int),
            BasicValueEnum::IntValue(int) if ty == ValType::I64 => FrameValue::I64(int),
            BasicValueEnum::FloatValue(float) if ty == ValType::F32 => FrameValue::F32(float),
            BasicValueEnum::FloatValue(float) if ty == ValType::F64 => FrameValue::F64(float),
            BasicValueEnum::VectorValue(vec) if ty == ValType::V128 => FrameValue::V128(vec),
            BasicValueEnum::PointerValue(ptr) => {
                if let ValType::Ref(ty) = ty {
                    FrameValue::Ref(RefValue { ptr, ty })
                } else {
                    bail!("mismatch type")
                }
            }
            _ => bail!("mismatch type"),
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

    /// This function create a new wasm block frame (block/loop/if)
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
            BlockInstType::Loop {
                entry_label: label, ..
            } => *label = this_block,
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
            .enter_block(inst, ty, this_block, then_block)
    }

    pub(crate) fn add_br_target(&self, relative_depth: u32) -> Result<BasicBlock<'ctx>> {
        if !self.current().last_block_is_unreachable() {
            let incoming_block = self.last_block();
            let ty = self.current().get_block_frame_ty(relative_depth)?;
            match &self.get_block_frame(relative_depth)?.inst {
                BlockInstType::Func { results, .. }
                | BlockInstType::Block { results }
                | BlockInstType::Else { results }
                | BlockInstType::If { results, .. } => {
                    self.current()
                        .add_phi_incoming(results, ty.results(), incoming_block)?;
                }
                BlockInstType::Loop { params, .. } => {
                    self.current()
                        .add_phi_incoming(params, ty.params(), incoming_block)?;
                }
            }
        }
        match &self.get_block_frame(relative_depth)?.inst {
            BlockInstType::Func { return_block, .. } => Ok(*return_block),
            BlockInstType::Block { .. } | BlockInstType::Else { .. } | BlockInstType::If { .. } => {
                self.get_block(relative_depth + 1)
            }
            BlockInstType::Loop {
                entry_label: label, ..
            } => Ok(*label),
        }
    }

    pub(crate) fn block_to_func_ty(&self, blockty: BlockType) -> FuncType {
        match blockty {
            BlockType::Empty => FuncType::new([], []),
            BlockType::Type(t) => FuncType::new([], [t]),
            BlockType::FuncType(f) => self.types[f].clone(),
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
                inst.set_atomic_ordering(AtomicOrdering::Acquire).unwrap();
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
        atomic: bool,
    ) -> Result<PointerValue<'ctx>> {
        if self.vmctx.cgopt.memory_mode != MemoryMode::SoftMMU {
            self.get_memory_ptr_direct(memarg, size, name, atomic)
        } else if self.vmctx.cgopt.softmmu_pte_size == PointerWidth::Bit32 {
            self.get_memory_ptr_softmmu(memarg, size, name, atomic)
        } else {
            self.get_memory_ptr_softmmu64(memarg, size, name, atomic)
        }
    }

    pub(crate) fn get_memory_ptr_direct(
        &mut self,
        memarg: &MemArg,
        size: u32,
        name: &str,
        atomic: bool,
    ) -> Result<PointerValue<'ctx>> {
        ensure!(memarg.memory == 0, "don't support multi-memory");
        let base = self.get_memory_base()?;
        let offset = self.frame_pop().context("get memory offset")?.get_i32()?;
        if atomic {
            self.check_memalign(offset, memarg.align)?;
        }
        let mut offset64 =
            self.builder
                .build_int_z_extend(offset, self.ctx.i64_type(), "addr_base")?;
        if memarg.offset != 0 {
            // https://github.com/WebAssembly/spec/issues/648
            // memarg.offset is added as unsigned 64bit integer on 64bit system
            let rhs = self.ctx.i64_type().const_int(memarg.offset, false);
            offset64 = self.builder.build_int_add(offset64, rhs, "addr_offset")?;
        }
        if self.vmctx.cgopt.memory_mode == MemoryMode::Branch {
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

    pub(crate) fn get_memory_ptr_softmmu(
        &mut self,
        memarg: &MemArg,
        _size: u32,
        _name: &str,
        atomic: bool,
    ) -> Result<PointerValue<'ctx>> {
        ensure!(memarg.memory == 0, "don't support multi-memory");
        let mut offset = self.frame_pop().context("get memory offset")?.get_i32()?;
        if atomic {
            self.check_memalign(offset, memarg.align)?;
        }
        if memarg.offset != 0 {
            // https://github.com/WebAssembly/spec/issues/648
            // this add may overflow
            let rhs = self.ctx.i32_type().const_int(memarg.offset, false);
            let overflow_add =
                Intrinsic::find("llvm.uadd.with.overflow").context("llvm.uadd.with.overflow")?;
            let overflow_add = overflow_add
                .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i32_type())])
                .context("llvm.uadd.with.overflow.i32")?;
            let val = self.builder.build_call(
                overflow_add,
                &[offset.into(), rhs.into()],
                "add_overflow",
            )?;
            let val = val.try_as_basic_value().expect_left("non void func");
            offset = self
                .builder
                .build_extract_value(val.into_struct_value(), 0, "offset")?
                .into_int_value();
            let overflow = self
                .builder
                .build_extract_value(val.into_struct_value(), 1, "overflow")?
                .into_int_value();
            self.trap_if(overflow, TrapEnum::MemoryOutOfBounds)?;
        }
        let pte_offset = self.builder.build_right_shift(
            offset,
            self.ctx.i32_type().const_int(16, false),
            false,
            "pte_offset",
        )?;
        let mmu_ptr =
            self.build_get_current_vmctx(self.vmctx.memory.as_ref().unwrap().softmmu, "softmmu")?;
        let pte_ptr = unsafe {
            self.builder.build_in_bounds_gep(
                self.ctx.i16_type(),
                mmu_ptr,
                &[pte_offset],
                "pte_addr",
            )?
        };
        let pn = self
            .builder
            .build_load(self.ctx.i16_type(), pte_ptr, "pn")?
            .into_int_value();
        let pn32 = self
            .builder
            .build_int_z_extend(pn, self.ctx.i32_type(), "pn32")?;
        let pahi = self.builder.build_left_shift(
            pn32,
            self.ctx.i32_type().const_int(16, false),
            "pahi",
        )?;
        let palo =
            self.builder
                .build_and(offset, self.ctx.i32_type().const_int(0xFFFF, false), "palo")?;
        let paddr = self.builder.build_or(pahi, palo, "paddr")?;
        let paddr = self
            .builder
            .build_int_to_ptr(paddr, self.ptr_ty(), "addr")?;
        Ok(paddr)
    }

    pub(crate) fn get_memory_ptr_softmmu64(
        &mut self,
        memarg: &MemArg,
        _size: u32,
        _name: &str,
        atomic: bool,
    ) -> Result<PointerValue<'ctx>> {
        ensure!(memarg.memory == 0, "don't support multi-memory");
        let mut offset = self.frame_pop().context("get memory offset")?.get_i32()?;
        if atomic {
            self.check_memalign(offset, memarg.align)?;
        }
        if memarg.offset != 0 {
            // https://github.com/WebAssembly/spec/issues/648
            // this add may overflow
            let rhs = self.ctx.i32_type().const_int(memarg.offset, false);
            let overflow_add =
                Intrinsic::find("llvm.uadd.with.overflow").context("llvm.uadd.with.overflow")?;
            let overflow_add = overflow_add
                .get_declaration(&self.module, &[BasicTypeEnum::IntType(self.ctx.i32_type())])
                .context("llvm.uadd.with.overflow.i32")?;
            let val = self.builder.build_call(
                overflow_add,
                &[offset.into(), rhs.into()],
                "add_overflow",
            )?;
            let val = val.try_as_basic_value().expect_left("non void func");
            offset = self
                .builder
                .build_extract_value(val.into_struct_value(), 0, "offset")?
                .into_int_value();
            let overflow = self
                .builder
                .build_extract_value(val.into_struct_value(), 1, "overflow")?
                .into_int_value();
            self.trap_if(overflow, TrapEnum::MemoryOutOfBounds)?;
        }
        let pte_offset = self.builder.build_right_shift(
            offset,
            self.ctx.i32_type().const_int(16, false),
            false,
            "pte_offset",
        )?;
        let mmu_ptr =
            self.build_get_current_vmctx(self.vmctx.memory.as_ref().unwrap().softmmu, "softmmu")?;
        let pte_ptr = unsafe {
            self.builder.build_in_bounds_gep(
                self.ctx.i64_type(),
                mmu_ptr,
                &[pte_offset],
                "pte_addr",
            )?
        };
        let pn = self
            .builder
            .build_load(self.ctx.i64_type(), pte_ptr, "pn")?
            .into_int_value();
        let pahi =
            self.builder
                .build_left_shift(pn, self.ctx.i64_type().const_int(16, false), "pahi")?;
        let palo =
            self.builder
                .build_and(offset, self.ctx.i32_type().const_int(0xFFFF, false), "palo")?;
        let palo64 = self
            .builder
            .build_int_z_extend(palo, self.ctx.i64_type(), "palo64")?;
        let paddr = self.builder.build_or(pahi, palo64, "paddr")?;
        let paddr = self
            .builder
            .build_int_to_ptr(paddr, self.ptr_ty(), "addr")?;
        Ok(paddr)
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

    fn build_pop_v128_and_bitcast(
        &mut self,
        ty: VectorType<'ctx>,
        name: &'static str,
    ) -> Result<VectorValue<'ctx>> {
        let val = self.frame_pop().context(name)?.get_v128()?;
        Ok(self
            .builder
            .build_bit_cast(val, ty, name)?
            .into_vector_value())
    }

    fn build_bitcast_and_push_v128(
        &mut self,
        val: VectorValue<'ctx>,
        name: &'static str,
    ) -> Result<()> {
        let val = self
            .builder
            .build_bit_cast(val, self.ctx.i64_type().vec_type(2), name)?
            .into_vector_value();
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    pub(crate) fn build_f32x4_binop(
        &mut self,
        name: &'static str,
        op: FloatPredicate,
    ) -> Result<()> {
        let ty = self.ctx.f32_type().vec_type(4);
        let rhs = self.build_pop_v128_and_bitcast(ty, name)?;
        let lhs = self.build_pop_v128_and_bitcast(ty, name)?;
        let val = self.builder.build_float_compare(op, lhs, rhs, name)?;
        let val =
            self.builder
                .build_int_s_extend(val, self.ctx.i32_type().vec_type(4), "i1toi32")?;
        self.build_bitcast_and_push_v128(val, name)
    }

    pub(crate) fn build_f64x2_binop(
        &mut self,
        name: &'static str,
        op: FloatPredicate,
    ) -> Result<()> {
        let ty = self.ctx.f64_type().vec_type(2);
        let rhs = self.build_pop_v128_and_bitcast(ty, name)?;
        let lhs = self.build_pop_v128_and_bitcast(ty, name)?;
        let val = self.builder.build_float_compare(op, lhs, rhs, name)?;
        let val =
            self.builder
                .build_int_s_extend(val, self.ctx.i64_type().vec_type(2), "i1toi64")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    pub(crate) fn build_v128_int_binop(
        &mut self,
        name: &'static str,
        ty: VectorType<'ctx>,
        op: IntPredicate,
    ) -> Result<()> {
        let rhs = self.build_pop_v128_and_bitcast(ty, name)?;
        let lhs = self.build_pop_v128_and_bitcast(ty, name)?;
        let val = self.builder.build_int_compare(op, lhs, rhs, name)?;
        let val = self.builder.build_int_s_extend(val, ty, "i1toi32")?;
        self.build_bitcast_and_push_v128(val, name)
    }

    /// extern "C-unwind" fn wa2x_type_check(vmctx: *const VMContext, type_index: i32, func: *const FuncRef)
    pub(crate) fn get_wasm_type_check(&mut self) -> FunctionValue<'ctx> {
        *self.builtins.type_check.get_or_init(|| {
            let ty = [
                self.ptr_ty().into(),
                self.ctx.i32_type().into(),
                self.ptr_ty().into(),
            ];
            let ty = self.ctx.void_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_type_check",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        })
    }

    pub(crate) fn get_branch_weights_0_1_metadata(&self) -> MetadataValue<'ctx> {
        *self.metadatas.branch_weights_0_1.get_or_init(|| {
            let branch_weight = self.ctx.metadata_string("branch_weights");
            let weight1 = self.ctx.i32_type().const_zero();
            let weight2 = self.ctx.i32_type().const_int(1, false);
            self.ctx
                .metadata_node(&[branch_weight.into(), weight1.into(), weight2.into()])
        })
    }

    pub(crate) fn get_branch_weights_1_0_metadata(&self) -> MetadataValue<'ctx> {
        *self.metadatas.branch_weights_1_0.get_or_init(|| {
            let branch_weight = self.ctx.metadata_string("branch_weights");
            let weight1 = self.ctx.i32_type().const_zero();
            let weight2 = self.ctx.i32_type().const_int(1, false);
            self.ctx
                .metadata_node(&[branch_weight.into(), weight2.into(), weight1.into()])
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

    fn trap_if(&mut self, val: IntValue<'ctx>, reason: TrapEnum) -> Result<()> {
        let branch_weight = self.get_branch_weights_0_1_metadata();
        let fail_block = self
            .ctx
            .insert_basic_block_after(self.last_block(), "check_fail");
        let this_name = format!("b{}{}", self.block_depth(), self.last_frame_name());
        let then_block = self.ctx.insert_basic_block_after(fail_block, &this_name);
        let branch = self
            .builder
            .build_conditional_branch(val, fail_block, then_block)?;
        let kind_id = self.ctx.get_kind_id("prof");
        branch.set_metadata(branch_weight, kind_id).unwrap();
        self.builder.position_at_end(fail_block);
        self.build_trap(reason)?;
        self.builder.position_at_end(then_block);
        self.append_basic_block_to_frame(then_block);
        Ok(())
    }

    fn check_float_to_int(
        &mut self,
        val: FloatValue<'ctx>,
        min_val: FloatValue<'ctx>,
        max_val: FloatValue<'ctx>,
    ) -> Result<()> {
        let is_nan = self
            .builder
            .build_float_compare(FloatPredicate::UNO, val, val, "is_nan")?;
        self.trap_if(is_nan, TrapEnum::BadConversionToInteger)?;

        let ge_max = self.builder.build_float_compare(
            FloatPredicate::OGE,
            val,
            max_val,
            "greater_than_maximum",
        )?;
        let le_min = self.builder.build_float_compare(
            FloatPredicate::OLE,
            val,
            min_val,
            "less_than_minimum",
        )?;
        let is_overflow = self.builder.build_or(ge_max, le_min, "overflow")?;
        self.trap_if(is_overflow, TrapEnum::IntegerOverflow)?;
        Ok(())
    }

    fn check_float_nan_quite_bit<T>(
        &self,
        val: T,
        is_f64: bool,
        is_vec: bool,
    ) -> Result<BasicValueEnum<'ctx>>
    where
        T: FloatMathValue<'ctx> + Into<BasicValueEnum<'ctx>> + Copy,
    {
        if self.vmctx.cgopt.nan_canon_mode == NanCanonMode::No {
            return Ok(val.into());
        }
        const NAN_BIT32_MSB: u64 = (std::f32::MANTISSA_DIGITS - 2) as u64;
        const NAN_BIT64_MSB: u64 = (std::f64::MANTISSA_DIGITS - 2) as u64;
        let (int_ty, float_ty, msb, vec_size) = if is_f64 {
            (self.ctx.i64_type(), self.ctx.f64_type(), NAN_BIT64_MSB, 2)
        } else {
            (self.ctx.i32_type(), self.ctx.f32_type(), NAN_BIT32_MSB, 4)
        };
        let (int_bty, float_bty) = if is_vec {
            (
                int_ty.vec_type(vec_size).as_basic_type_enum(),
                float_ty.vec_type(vec_size).as_basic_type_enum(),
            )
        } else {
            (int_ty.as_basic_type_enum(), float_ty.as_basic_type_enum())
        };
        let intval = self.builder.build_bit_cast(val, int_bty, "float_to_int")?;
        let is_nan = self
            .builder
            .build_float_compare(FloatPredicate::UNO, val, val, "is_nan")?;
        let branch_weight = self.get_branch_weights_0_1_metadata();

        let new_intval = match self.vmctx.cgopt.nan_canon_mode {
            NanCanonMode::Full => {
                const CANON_F32_NAN: u32 = 0x7fc0_0000;
                const CANON_F64_NAN: u64 = 0x7ff8_0000_0000_0000;
                let intval = if is_f64 {
                    int_ty.const_int(CANON_F64_NAN, false)
                } else {
                    int_ty.const_int(CANON_F32_NAN as u64, false)
                };
                if is_vec {
                    VectorType::const_vector(vec![intval; vec_size as usize].as_ref())
                        .as_basic_value_enum()
                } else {
                    intval.as_basic_value_enum()
                }
            }
            NanCanonMode::MSB => {
                let quiet_bit = int_ty.const_int(1 << msb, false);
                if is_vec {
                    let quiet_bit =
                        VectorType::const_vector(vec![quiet_bit; vec_size as usize].as_ref());
                    self.builder
                        .build_or(intval.into_vector_value(), quiet_bit, "float_set_quiet_bit")?
                        .as_basic_value_enum()
                } else {
                    self.builder
                        .build_or(intval.into_int_value(), quiet_bit, "float_set_quiet_bit")?
                        .as_basic_value_enum()
                }
            }
            NanCanonMode::No => unreachable!(),
        };
        let new_float = self
            .builder
            .build_bit_cast(new_intval, float_bty, "int_to_float")?;
        let res = self
            .builder
            .build_select(is_nan, new_float, val.into(), "canon_nan")?;
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        inst.set_metadata(branch_weight, self.ctx.get_kind_id("prof"))
            .unwrap();
        Ok(res)
    }

    fn check_memalign(&mut self, ptr: IntValue<'ctx>, align: u8) -> Result<()> {
        let align = 2u32.pow(align as u32);
        let mask = self.ctx.i32_type().const_int(align as u64 - 1, false);
        let not_aligned = self.builder.build_and(ptr, mask, "is_aligned")?;
        let not_aligned = self.builder.build_int_compare(
            IntPredicate::NE,
            not_aligned,
            self.ctx.i32_type().const_zero(),
            "not_aligned",
        )?;
        self.trap_if(not_aligned, TrapEnum::HeapMisaligned)
    }

    fn build_int_load(
        &mut self,
        memarg: &MemArg,
        is64bit: bool,
        size: u32,
        ty: IntType<'ctx>,
        sign: bool,
        atomic: bool,
    ) -> Result<()> {
        let ptr = self.get_memory_ptr(memarg, size, "load.ptr", atomic)?;
        let mut val = self.builder.build_load(ty, ptr, "load")?.into_int_value();
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        if atomic {
            inst.set_atomic_ordering(AtomicOrdering::SequentiallyConsistent)
                .unwrap();
            inst.set_volatile(true).unwrap();
        }
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let need_resize = if is64bit { size != 8 } else { size != 4 };
        if need_resize {
            let newty = if is64bit {
                self.ctx.i64_type()
            } else {
                self.ctx.i32_type()
            };
            if sign {
                val = self
                    .builder
                    .build_int_s_extend(val, newty, "load.s_extend")?;
            } else {
                val = self
                    .builder
                    .build_int_z_extend(val, newty, "load.z_extend")?;
            }
        }
        if is64bit {
            self.frame_push(FrameValue::I64(val));
        } else {
            self.frame_push(FrameValue::I32(val));
        };
        Ok(())
    }

    fn build_int_store(
        &mut self,
        memarg: &MemArg,
        is64bit: bool,
        size: u32,
        ty: IntType<'ctx>,
        atomic: bool,
    ) -> Result<()> {
        let val = self.frame_pop().context("store.val")?;
        let mut val = if is64bit {
            val.get_i64()?
        } else {
            val.get_i32()?
        };
        let need_resize = if is64bit { size != 8 } else { size != 4 };
        if need_resize {
            val = self.builder.build_int_cast(val, ty, "store.cast")?;
        }
        let ptr = self.get_memory_ptr(memarg, size, "store.ptr", atomic)?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        if atomic {
            inst.set_atomic_ordering(AtomicOrdering::SequentiallyConsistent)
                .unwrap();
            inst.set_volatile(true).unwrap();
        }
        Ok(())
    }

    fn build_v128_load(
        &mut self,
        memarg: &MemArg,
        size: u32,
        ty: VectorType<'ctx>,
        sign: bool,
    ) -> Result<()> {
        let ptr = self.get_memory_ptr(&memarg, size, "v128.load.ptr", false)?;
        let mut val = self
            .builder
            .build_load(ty, ptr, "v128.load")?
            .into_vector_value();
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        let alignment = if !self.vmctx.cgopt.enable_simd_strict_align {
            1u32
        } else {
            2u32.pow(memarg.align as u32)
        };
        inst.set_alignment(alignment).unwrap();
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        if size != 16 {
            // need resize
            let vec_size = ty.get_size();
            let newty = if vec_size == 8 {
                self.ctx.i16_type().vec_type(vec_size)
            } else if vec_size == 4 {
                self.ctx.i32_type().vec_type(vec_size)
            } else if vec_size == 2 {
                self.ctx.i64_type().vec_type(vec_size)
            } else {
                unreachable!()
            };
            if sign {
                val = self
                    .builder
                    .build_int_s_extend(val, newty, "v128.load.s_extend")?;
            } else {
                val = self
                    .builder
                    .build_int_z_extend(val, newty, "v128.load.z_extend")?;
            }
        }
        self.build_bitcast_and_push_v128(val, "v128.load.bitcast")
    }

    fn build_v128_bit_shift(
        &mut self,
        ty: VectorType<'ctx>,
        left_shift: bool,
        sign: bool,
    ) -> Result<()> {
        let mut rhs = self.frame_pop().context("v128.shift.rhs")?.get_i32()?;
        let bit_width = ty.get_element_type().into_int_type().get_bit_width();
        rhs = self.builder.build_and(
            rhs,
            self.ctx.i32_type().const_int(bit_width as u64 - 1, false),
            "v128.shift.offset_mask",
        )?;
        let lhs = self.build_pop_v128_and_bitcast(ty, "v128.shift.lhs")?;
        if bit_width != 64 {
            rhs = self.builder.build_int_truncate(
                rhs,
                ty.get_element_type().into_int_type(),
                "v128.shift.int_trunc",
            )?;
        } else {
            rhs = self.builder.build_int_z_extend(
                rhs,
                ty.get_element_type().into_int_type(),
                "v128.shift.int_z_extend",
            )?;
        }
        let zeros = vec![
            ty.get_element_type().into_int_type().const_int(0u64, false);
            ty.get_size() as usize
        ];
        let zeros = VectorType::const_vector(&zeros);
        let vector = ty.get_undef();
        let rhs = self.builder.build_insert_element(
            vector,
            rhs,
            self.ctx.i32_type().const_int(0u64, false),
            "v128.shift.insertElement",
        )?;
        let rhs = self
            .builder
            .build_shuffle_vector(rhs, vector, zeros, "v128.shift.shuffle")?;
        let val = if left_shift {
            self.builder.build_left_shift(lhs, rhs, "v128.shl")?
        } else {
            self.builder.build_right_shift(lhs, rhs, sign, "v128.shr")?
        };
        self.build_bitcast_and_push_v128(val, "v128.shift.bitcast")
    }

    fn build_v128_store(&mut self, memarg: &MemArg, size: u32) -> Result<()> {
        let val = self.frame_pop().context("v128.store")?.get_v128()?;
        let ptr = self.get_memory_ptr(&memarg, size, "v128.store.ptr", false)?;
        let inst = self.builder.build_store(ptr, val)?;
        let alignment = if !self.vmctx.cgopt.enable_simd_strict_align {
            1u32
        } else {
            2u32.pow(memarg.align as u32)
        };
        inst.set_alignment(alignment).unwrap();
        Ok(())
    }

    fn build_v128_splat(
        &self,
        val: BasicValueEnum<'ctx>,
        ty: VectorType<'ctx>,
    ) -> Result<VectorValue<'ctx>> {
        let vector = ty.get_undef();
        let size = ty.get_size();
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(0u64, false),
            "v128.load.splat.insertElement",
        )?;
        let zeros = vec![self.ctx.i32_type().const_zero(); size as usize];
        let vector = self.builder.build_shuffle_vector(
            vector,
            vector,
            VectorType::const_vector(&zeros),
            "v128.load.splat.shuffle",
        )?;
        Ok(vector)
    }

    fn build_v128_load_splat(
        &mut self,
        memarg: &MemArg,
        size: u32,
        ty: IntType<'ctx>,
    ) -> Result<()> {
        let ptr = self.get_memory_ptr(&memarg, size, "v128.load.splat.ptr", false)?;
        let val = self
            .builder
            .build_load(ty, ptr, "v128.load.splat.load")?
            .into_int_value();
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        let alignment = if !self.vmctx.cgopt.enable_simd_strict_align {
            1u32
        } else {
            2u32.pow(memarg.align as u32)
        };
        inst.set_alignment(alignment).unwrap();
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let ty = ty.vec_type(self.ctx.i128_type().get_bit_width() / ty.get_bit_width());
        let val = self.build_v128_splat(val.into(), ty)?;
        self.build_bitcast_and_push_v128(val, "v128.load.splat.bitcast")
    }

    fn build_v128_load_lane(
        &mut self,
        memarg: &MemArg,
        ty: VectorType<'ctx>,
        lane: u8,
        size: u32,
    ) -> Result<()> {
        let int_ty = ty.get_element_type().into_int_type();
        let val2 = self.build_pop_v128_and_bitcast(ty, "v128.load_lane")?;
        let ptr = self.get_memory_ptr(&memarg, size, "v128.load_lane.ptr", false)?;
        let val1 = self
            .builder
            .build_load(int_ty, ptr, "v128.load_lane.val2")?
            .into_int_value();
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let val = self.builder.build_insert_element(
            val2,
            val1,
            self.ctx.i32_type().const_int(lane as u64, false),
            "v128.load_lane.val",
        )?;
        self.build_bitcast_and_push_v128(val, "v128.load_lane.bitcast")
    }

    fn build_v128_store_lane(
        &mut self,
        memarg: &MemArg,
        ty: VectorType<'ctx>,
        lane: u8,
        size: u32,
    ) -> Result<()> {
        let val = self.build_pop_v128_and_bitcast(ty, "v128.store_lane.val")?;
        let ptr = self.get_memory_ptr(&memarg, size, "v128.store_lane.ptr", false)?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "v128.store_lane.extract",
            )?
            .into_int_value();
        self.builder.build_store(ptr, val)?;
        Ok(())
    }

    fn build_v128_all_true(&mut self, ty: VectorType<'ctx>) -> Result<()> {
        let ty_size = ty.get_size();
        let intrinsic_ty = self.ctx.bool_type().vec_type(ty_size);
        let val = self.build_pop_v128_and_bitcast(ty, "v128.all_true.val")?;
        let vec_and =
            Intrinsic::find("llvm.vector.reduce.and").context("llvm.vector.reduce.and")?;
        let vec_and = vec_and
            .get_declaration(&self.module, &[intrinsic_ty.into()])
            .context("llvm.vector.reduce.and.dec")?;
        let const_vec = vec![ty.get_element_type().const_zero(); ty_size as usize];
        let zeros = VectorType::const_vector(&const_vec);
        let cond =
            self.builder
                .build_int_compare(IntPredicate::NE, val, zeros, "v128.all_true.icmp")?;
        let res =
            self.builder
                .build_call(vec_and, &[cond.into()], "v128.all_true.call_intrinsic")?;
        let res = res
            .try_as_basic_value()
            .expect_left("non void func")
            .into_int_value();
        let res =
            self.builder
                .build_int_z_extend(res, self.ctx.i32_type(), "v128.all_true.int_zext")?;
        self.frame_push(FrameValue::I32(res));
        Ok(())
    }

    fn build_v128_bitmask(&mut self, ty: VectorType<'ctx>) -> Result<()> {
        let val = self.build_pop_v128_and_bitcast(ty, "v128.bitmask.val")?;
        let elem_ty = ty.get_element_type().into_int_type();
        let bit_width = elem_ty.get_bit_width();
        let vec_size = ty.get_size();
        let const_vec = vec![elem_ty.const_int((bit_width - 1) as u64, false); vec_size as usize];
        let sign_pos = VectorType::const_vector(&const_vec);
        let mut val = self
            .builder
            .build_right_shift(val, sign_pos, false, "v128.bitmask.lshr")?;
        if bit_width > 16 {
            val = self.builder.build_int_truncate(
                val,
                self.ctx.i16_type().vec_type(vec_size),
                "v128.bitmask.trunc",
            )?;
        } else if bit_width < 16 {
            val = self.builder.build_int_z_extend(
                val,
                self.ctx.i16_type().vec_type(vec_size),
                "v128.bitmask.int_zext",
            )?;
        }
        let mut const_vec = vec![];
        for i in 0..vec_size {
            const_vec.push(self.ctx.i16_type().const_int(i as u64, false));
        }
        let pos = VectorType::const_vector(&const_vec);
        let val = self
            .builder
            .build_left_shift(val, pos, "v128.bitmask.shl")?;
        let vec_or = Intrinsic::find("llvm.vector.reduce.or").context("llvm.vector.reduce.or")?;
        let vec_or = vec_or
            .get_declaration(
                &self.module,
                &[self.ctx.i16_type().vec_type(vec_size).into()],
            )
            .context("llvm.vector.reduce.or.dec")?;
        let res = self
            .builder
            .build_call(vec_or, &[val.into()], "v128.bitmask.call_intrinsic")?;
        let mut res = res
            .try_as_basic_value()
            .expect_left("non void func")
            .into_int_value();
        res = self
            .builder
            .build_int_z_extend(res, self.ctx.i32_type(), "v128.bitmask.int_zext")?;
        self.frame_push(FrameValue::I32(res));
        Ok(())
    }

    fn build_v128_narrow(
        &mut self,
        from: IntType<'ctx>,
        to: IntType<'ctx>,
        min: u64,
        max: u64,
        bits: u32,
        signed: bool,
    ) -> Result<()> {
        ensure!(
            from.get_bit_width() > to.get_bit_width(),
            "invalid v128 narrow operation"
        );
        let from_size = bits / from.get_bit_width();
        let from_vec = from.vec_type(from_size);
        let val2 = self.build_pop_v128_and_bitcast(from_vec, "v128.narrow.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(from_vec, "v128.narrow.val1")?;
        let val = if self.vmctx.cgopt.is_x86()
            && self.vmctx.cgopt.has_feature("sse4.1")
            && self.vmctx.cgopt.has_feature("sse2")
        {
            let intrinsic = if from.get_bit_width() == 16 {
                if signed {
                    "llvm.x86.sse2.packsswb.128"
                } else {
                    "llvm.x86.sse2.packuswb.128"
                }
            } else {
                if signed {
                    "llvm.x86.sse2.packssdw.128"
                } else {
                    "llvm.x86.sse41.packusdw"
                }
            };
            let packswb = Intrinsic::find(intrinsic).context("packswb")?;
            let packswb = packswb
                .get_declaration(&self.module, &[])
                .context("packswb")?;
            self.builder
                .build_call(
                    packswb,
                    &[val1.into(), val2.into()],
                    "v128.narrow.call_intrinsic",
                )?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value()
        } else {
            let to_size = bits / to.get_bit_width();
            let const_vec = vec![from.const_int(min, signed); from_size as usize];
            let const_vec = VectorType::const_vector(&const_vec);
            let smax_func = Intrinsic::find("llvm.smax").context("llvm.smax")?;
            let smax_func = smax_func
                .get_declaration(&self.module, &[from_vec.into()])
                .context("llvm.smax")?;
            let val2 = self
                .builder
                .build_call(
                    smax_func,
                    &[val2.into(), const_vec.into()],
                    "v128.narrow.call_smax",
                )?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value();
            let val1 = self
                .builder
                .build_call(
                    smax_func,
                    &[val1.into(), const_vec.into()],
                    "v128.narrow.call_smax",
                )?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value();

            let const_vec = vec![from.const_int(max, signed); from_size as usize];
            let const_vec = VectorType::const_vector(&const_vec);
            let smin_func = Intrinsic::find("llvm.smin").context("llvm.smin")?;
            let smin_func = smin_func
                .get_declaration(&self.module, &[from_vec.into()])
                .context("llvm.smin")?;
            let val2 = self
                .builder
                .build_call(
                    smin_func,
                    &[val2.into(), const_vec.into()],
                    "v128.narrow.call_smin",
                )?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value();
            let val1 = self
                .builder
                .build_call(
                    smin_func,
                    &[val1.into(), const_vec.into()],
                    "v128.narrow.call_smin",
                )?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value();

            let val2 = self.builder.build_int_truncate(
                val2,
                to.vec_type(from_size),
                "v128.narrow.trunc",
            )?;
            let val1 = self.builder.build_int_truncate(
                val1,
                to.vec_type(from_size),
                "v128.narrow.trunc",
            )?;
            let mut mask = vec![];
            for i in 0..to_size {
                mask.push(self.ctx.i32_type().const_int(i as u64, false));
            }
            let mask = VectorType::const_vector(&mask);
            self.builder
                .build_shuffle_vector(val1, val2, mask, "v128.narrow.shuffle_vec")?
        };
        self.build_bitcast_and_push_v128(val, "v128.narrow.bitcast")
    }

    fn build_v128_extend_inner(
        &self,
        val: VectorValue<'ctx>,
        to: IntType<'ctx>,
        bits: u32,
        low_ext: bool,
        sign: bool,
    ) -> Result<VectorValue<'ctx>> {
        let to_size = bits / to.get_bit_width();
        let mut const_vec = vec![];
        for i in 0..to_size {
            const_vec.push(self.ctx.i32_type().const_int(
                if low_ext {
                    i as u64
                } else {
                    (i + to_size) as u64
                },
                false,
            ));
        }
        let mask = VectorType::const_vector(&const_vec);
        let val = self
            .builder
            .build_shuffle_vector(val, val, mask, "v128.extend.shuffle")?;
        let val = if sign {
            self.builder
                .build_int_s_extend(val, to.vec_type(to_size), "v128.extend.sext")?
        } else {
            self.builder
                .build_int_z_extend(val, to.vec_type(to_size), "v128.extend.zext")?
        };
        Ok(val)
    }

    fn build_v128_extend(
        &mut self,
        from: IntType<'ctx>,
        to: IntType<'ctx>,
        bits: u32,
        low_ext: bool,
        sign: bool,
    ) -> Result<()> {
        ensure!(
            from.get_bit_width() < to.get_bit_width(),
            "invalid v128 extend opreation"
        );
        let from_size = bits / from.get_bit_width();
        let val = self.build_pop_v128_and_bitcast(from.vec_type(from_size), "v128.extend.val")?;
        let val = self.build_v128_extend_inner(val, to, bits, low_ext, sign)?;
        self.build_bitcast_and_push_v128(val, "v128.extend.bitcast")
    }

    fn build_v128_extmul(
        &mut self,
        from: IntType<'ctx>,
        to: IntType<'ctx>,
        bits: u32,
        low_ext: bool,
        sign: bool,
    ) -> Result<()> {
        ensure!(
            from.get_bit_width() < to.get_bit_width(),
            "invalid v128 extmul opreation"
        );
        let from_size = bits / from.get_bit_width();
        let val2 = self.build_pop_v128_and_bitcast(from.vec_type(from_size), "v128.extmul.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(from.vec_type(from_size), "v128.extmul.val1")?;
        let val2 = self.build_v128_extend_inner(val2, to, bits, low_ext, sign)?;
        let val1 = self.build_v128_extend_inner(val1, to, bits, low_ext, sign)?;
        let val = self.builder.build_int_mul(val1, val2, "v128.extmul")?;
        self.build_bitcast_and_push_v128(val, "v128.extmul.bitcast")
    }

    fn set_last_instruction_atomic(&mut self, ordering: AtomicOrdering) -> Result<()> {
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_atomic_ordering(ordering)
            .unwrap();
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_volatile(true)
            .unwrap();
        Ok(())
    }

    fn build_atomic_rmw(
        &mut self,
        memarg: &MemArg,
        op: AtomicRMWBinOp,
        is64bit: bool,
        size: u32,
        ty: IntType<'ctx>,
    ) -> Result<()> {
        let need_resize = if is64bit { size != 8 } else { size != 4 };
        let value = self.frame_pop().context("atomic.rmw.value")?;
        let mut value = if is64bit {
            value.get_i64()?
        } else {
            value.get_i32()?
        };
        if need_resize {
            value = self
                .builder
                .build_int_truncate(value, ty, "atomic.rmw.value.truncate")?;
        }
        let ptr = self.get_memory_ptr(memarg, size, "atomic.rmw.ptr", true)?;
        let mut res =
            self.builder
                .build_atomicrmw(op, ptr, value, AtomicOrdering::SequentiallyConsistent)?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_volatile(true)
            .unwrap();
        if need_resize {
            let ty = if is64bit {
                self.ctx.i64_type()
            } else {
                self.ctx.i32_type()
            };
            res = self
                .builder
                .build_int_z_extend(res, ty, "atomic.rmw.z_extend")?;
        }
        if is64bit {
            self.frame_push(FrameValue::I64(res))
        } else {
            self.frame_push(FrameValue::I32(res))
        }
        Ok(())
    }

    fn build_atomic_cmpxchg(
        &mut self,
        memarg: &MemArg,
        is64bit: bool,
        size: u32,
        ty: IntType<'ctx>,
    ) -> Result<()> {
        let need_resize = if is64bit { size != 8 } else { size != 4 };
        let replacement = self.frame_pop().context("atomic.cmpxchg.replacement")?;
        let mut replacement = if is64bit {
            replacement.get_i64()?
        } else {
            replacement.get_i32()?
        };
        let expected = self.frame_pop().context("atomic.cmpxchg.expected")?;
        let mut expected = if is64bit {
            expected.get_i64()?
        } else {
            expected.get_i32()?
        };
        if need_resize {
            replacement = self.builder.build_int_truncate(
                replacement,
                ty,
                "atomic.cmpxchg.replacement.truncate",
            )?;
            expected = self.builder.build_int_truncate(
                expected,
                ty,
                "atomic.cmpxchg.expected.truncate",
            )?;
        }
        let ptr = self.get_memory_ptr(memarg, size, "atomic.rmw.ptr", true)?;
        let res = self.builder.build_cmpxchg(
            ptr,
            expected,
            replacement,
            AtomicOrdering::SequentiallyConsistent,
            AtomicOrdering::SequentiallyConsistent,
        )?;
        self.last_block()
            .get_last_instruction()
            .context("last inst")?
            .set_volatile(true)
            .unwrap();
        // struct is { loaded: i32, equal: i1 }
        let mut res = self
            .builder
            .build_extract_value(res, 0, "atomic.rmw.loaded")?
            .into_int_value();
        if need_resize {
            let ty = if is64bit {
                self.ctx.i64_type()
            } else {
                self.ctx.i32_type()
            };
            res = self
                .builder
                .build_int_z_extend(res, ty, "atomic.rmw.z_extend")?;
        }
        if is64bit {
            self.frame_push(FrameValue::I64(res))
        } else {
            self.frame_push(FrameValue::I32(res))
        }
        Ok(())
    }

    fn build_global_atomic_rmw(
        &mut self,
        op: AtomicRMWBinOp,
        ordering: Ordering,
        global_index: u32,
    ) -> Result<()> {
        let value = self.frame_pop().context("atomic.rmw.value")?;
        match self
            .vmctx
            .globals
            .get(global_index as usize)
            .context("global.atomic.rmw")?
        {
            AOTGlobal::Const(_) => {
                bail!("global.atomic.rmw on const global {}", global_index)
            }
            AOTGlobal::Defined(g) => {
                let mut ptr =
                    self.build_get_current_vmctx(g.index, &format!("global{}_ptr", global_index))?;
                let ty = g.ty;
                let value = match ty {
                    ValType::I32 => value.get_i32()?,
                    ValType::I64 => value.get_i64()?,
                    _ => bail!("unsupported type for global.atomic.rmw: {:?}", ty),
                };
                if g.indirect() {
                    ptr = self
                        .builder
                        .build_load(
                            self.ptr_ty(),
                            ptr,
                            &format!("global{}_export_ptr", global_index),
                        )?
                        .into_pointer_value();
                }
                let ordering = match ordering {
                    Ordering::AcqRel => AtomicOrdering::AcquireRelease,
                    Ordering::SeqCst => AtomicOrdering::SequentiallyConsistent,
                };
                let val = self.builder.build_atomicrmw(op, ptr, value, ordering)?;
                match ty {
                    ValType::I32 => self.frame_push(FrameValue::I32(val)),
                    ValType::I64 => self.frame_push(FrameValue::I64(val)),
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }

    fn build_get_table_len(&mut self, table_index: u32) -> Result<IntValue<'ctx>> {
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
        Ok(len)
    }

    fn build_get_table_src(&mut self, table_index: u32) -> Result<PointerValue<'ctx>> {
        let table_index = table_index as usize;
        ensure!(
            table_index < self.vmctx.tables.len(),
            "table index out of bound"
        );
        let table = self.vmctx.tables[table_index].clone();

        let mut table_ptr =
            self.build_get_current_vmctx(table.index, &format!("table{}_ptr", table_index))?;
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
        Ok(table_ptr)
    }
}

macro_rules! nogc_atomic {
    (GlobalAtomicGet $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicSet $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwAdd $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwSub $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwAnd $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwOr $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwXor $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwXchg $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (GlobalAtomicRmwCmpxchg $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (TableAtomicGet $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (TableAtomicSet $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (TableAtomicRmwXchg $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (TableAtomicRmwCmpxchg $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    ($op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {
        fn $visit(&mut self $($(,$arg: $argty)*)?) -> Self::Output {
            bail!("unimplemented phase 1 proposal: shared everything threads + GC, op: {}", stringify!($op))
        }
    };
}

macro_rules! define_unimplemented {
    (@mvp $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@reference_types $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@sign_extension $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@saturating_float_to_int $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@bulk_memory $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@tail_call $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@function_references $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@threads $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@simd $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@relaxed_simd $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {};
    (@gc $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {
        fn $visit(&mut self $($(,$arg: $argty)*)?) -> Self::Output {
            bail!("unimplemented phase 4 proposal: Garbage collection, op: {}", stringify!($op))
        }
    };
    (@exceptions $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {
        fn $visit(&mut self $($(,$arg: $argty)*)?) -> Self::Output {
            bail!("unimplemented phase 3 proposal: exception-handling, op: {}", stringify!($op))
        }
    };
    (@legacy_exceptions $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {
        fn $visit(&mut self $($(,$arg: $argty)*)?) -> Self::Output {
            bail!("unimplemented phase 3 proposal: (legacy) exception-handling, op: {}", stringify!($op))
        }
    };
    (@memory_control $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {
        fn $visit(&mut self $($(,$arg: $argty)*)?) -> Self::Output {
            bail!("unimplemented phase 1 proposal: memory control, op: {}", stringify!($op))
        }
    };
    (@shared_everything_threads $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident) => {
        nogc_atomic!($op $({ $($arg: $argty),* })? => $visit);
    };
}

macro_rules! define_visit_operator {
    ($( @$proposal:ident $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident)*) => {
        $(
            define_unimplemented!( @$proposal $op $({ $($arg: $argty),* })? => $visit );
        )*
    };
}

impl<'ctx> VisitOperator<'ctx> for ModuleContext<'ctx> {
    type Output = Result<()>;

    wasmparser::for_each_operator!(define_visit_operator);

    // 2.4.8. Control Instructions

    fn visit_unreachable(&mut self) -> Self::Output {
        self.build_trap(TrapEnum::UnreachableCodeReached)?;
        self.current_mut().enter_unreachable_state();
        let kind_id = self.ctx.get_kind_id("prof");
        for br_inst in &self.get_block_frame(0)?.br_inst {
            match br_inst {
                BrInst::Branch(br) => {
                    let branch_weights = if br.is_then {
                        self.get_branch_weights_0_1_metadata()
                    } else {
                        self.get_branch_weights_1_0_metadata()
                    };
                    br.inst.set_metadata(branch_weights, kind_id).unwrap();
                }
                BrInst::Switch(switch) => {
                    let idx = match switch.br_idx {
                        None => 1,
                        Some(idx) => idx + 2,
                    };
                    if let Some(meta) = switch.inst.get_metadata(kind_id) {
                        let mut node_value = meta.get_node_values();
                        node_value[idx as usize] = self.ctx.i32_type().const_zero().into();
                        let metadata = self.ctx.metadata_node(&node_value);
                        meta.replace_all_uses_with(&metadata);
                    } else {
                        let branch_weights = self.ctx.metadata_string("branch_weights");
                        let mut values: Vec<BasicMetadataValueEnum> =
                            vec![
                                self.ctx.i32_type().const_int(1u64, false).into();
                                switch.total as usize
                            ];
                        values.insert(0, branch_weights.into());
                        values[idx as usize] = self.ctx.i32_type().const_zero().into();
                        let metadata = self.ctx.metadata_node(&values);
                        switch.inst.set_metadata(metadata, kind_id).unwrap();
                    }
                }
            }
        }
        Ok(())
    }

    fn visit_nop(&mut self) -> Self::Output {
        Ok(())
    }

    fn visit_block(&mut self, blockty: BlockType) -> Self::Output {
        let ty = self.block_to_func_ty(blockty);
        self.enter_block(BlockInstType::Block { results: vec![] }, ty.clone())?;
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
                    BlockInstType::Block { results: result } => result.push(phi),
                    _ => unreachable!(),
                }
            }
        }
        self.builder.position_at_end(this_block);
        Ok(())
    }

    fn visit_loop(&mut self, blockty: BlockType) -> Self::Output {
        let ty = self.block_to_func_ty(blockty);
        let incoming_block = self.last_block();
        self.enter_block(
            BlockInstType::Loop {
                params: vec![],
                entry_label: self.last_block(), // replaced by enter_block to this_block;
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
            for (i, &ty) in param.iter().enumerate() {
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
        let cond = self.get_i32_to_i1()?;
        self.enter_block(
            BlockInstType::If {
                params: vec![],
                results: vec![],
                else_block: self.last_block(), // replaced by enter_block to new_block;
            },
            ty.clone(),
        )?;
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
            let results_ty = ty.results();
            for &ty in results_ty {
                let phi = self.builder.build_phi(self.map_wasm_type(ty), &name)?;
                match &mut self.get_block_frame_mut(0)?.inst {
                    BlockInstType::If { results, .. } => results.push(phi),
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
        let else_block = self.current_mut().enter_else()?;
        self.builder
            .build_unconditional_branch(self.get_block(1)?)?;
        self.builder.position_at_end(else_block);
        Ok(())
    }

    // TODO: insert exceptions proposal here

    fn visit_end(&mut self) -> Self::Output {
        if self.current().is_init {
            return Ok(());
        }
        let inst = self.current_mut().exit_block()?;
        match inst {
            BlockInstType::Func { return_block, .. } => {
                self.builder.build_unconditional_branch(return_block)?;
            }
            BlockInstType::Loop { .. }
            | BlockInstType::Block { .. }
            | BlockInstType::Else { .. } => {
                let target = self.last_block();
                self.builder.build_unconditional_branch(target)?;
                self.builder.position_at_end(target);
            }
            BlockInstType::If { else_block, .. } => {
                let target = self.last_block();
                self.builder.build_unconditional_branch(target)?;
                self.builder.position_at_end(else_block);
                self.builder.build_unconditional_branch(target)?;
                self.builder.position_at_end(target);
            }
        }
        Ok(())
    }

    fn visit_br(&mut self, relative_depth: u32) -> Self::Output {
        let target_block = self.add_br_target(relative_depth)?;
        self.builder.build_unconditional_branch(target_block)?;
        self.current_mut().enter_unreachable_state();
        Ok(())
    }

    fn visit_br_if(&mut self, relative_depth: u32) -> Self::Output {
        let cond = self.get_i32_to_i1()?;
        let current_block = self.last_block();
        let target_block = self.add_br_target(relative_depth)?;
        let else_name = format!("b{}{}", self.block_depth() - 1, self.last_frame_name());
        let else_block = self.ctx.insert_basic_block_after(current_block, &else_name);
        let inst = self
            .builder
            .build_conditional_branch(cond, target_block, else_block)?;
        self.append_basic_block_to_frame(else_block);
        self.get_block_frame_mut(0)?
            .br_inst
            .push(BrInst::Branch(CondBranch {
                inst,
                is_then: false,
            }));
        self.get_block_frame_mut(relative_depth)?
            .br_inst
            .push(BrInst::Branch(CondBranch {
                inst,
                is_then: true,
            }));
        self.builder.position_at_end(else_block);
        Ok(())
    }

    fn visit_br_table(&mut self, targets: BrTable<'ctx>) -> Self::Output {
        let val = self.frame_pop().context("br_table")?.get_i32()?;
        let mut cases = vec![];
        for (val, depth) in targets.targets().enumerate() {
            let depth = depth?;
            let target_block = self.add_br_target(depth)?;
            let val = self.ctx.i32_type().const_int(val as u64, false);
            cases.push((val, target_block));
        }
        let default_depth = targets.default();
        let else_block = self.add_br_target(default_depth)?;
        let inst = self.builder.build_switch(val, else_block, &cases)?;
        for (idx, depth) in targets.targets().enumerate() {
            let depth = depth?;
            self.get_block_frame_mut(depth)?
                .br_inst
                .push(BrInst::Switch(SwitchInst {
                    inst,
                    br_idx: Some(idx as u32),
                    total: (cases.len() + 1) as u32,
                }));
        }
        self.get_block_frame_mut(default_depth)?
            .br_inst
            .push(BrInst::Switch(SwitchInst {
                inst,
                br_idx: None,
                total: (cases.len() + 1) as u32,
            }));
        self.current_mut().enter_unreachable_state();
        Ok(())
    }

    fn visit_return(&mut self) -> Self::Output {
        let func_depth = self.block_depth() - 1;
        let target_block = self.add_br_target(func_depth as u32)?;
        self.builder.build_unconditional_branch(target_block)?;
        self.current_mut().enter_unreachable_state();
        Ok(())
    }

    fn visit_call(&mut self, function_index: u32) -> Self::Output {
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
        for param in ty.params().iter().rev() {
            let val = self.frame_pop().context("call")?;
            ensure!(
                *param == val.ty(),
                "call: param type mismatch: {param:?} != {:?}",
                val.ty()
            );
            let val = match val {
                FrameValue::I32(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::I64(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::F32(float) => BasicMetadataValueEnum::FloatValue(float),
                FrameValue::F64(float) => BasicMetadataValueEnum::FloatValue(float),
                FrameValue::Ref(r) => BasicMetadataValueEnum::PointerValue(r.ptr),
                FrameValue::V128(v) => BasicMetadataValueEnum::VectorValue(v),
                FrameValue::Block(_) => unreachable!(),
            };
            args.push(val)
        }
        if self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam {
            let vmctx = self.get_current_vmctx_ptr()?.into();
            args.push(vmctx)
        }
        args.reverse();
        let buf = if ty.results().len() > 1 {
            let array_size: usize = ty.results().iter().skip(1).map(|ty| ty.size()).sum();
            let buf = self.builder.build_array_alloca(
                self.ctx.i64_type(),
                self.ctx.i32_type().const_int(array_size as u64, false),
                "result_buffer",
            )?;
            args.push(buf.into());
            Some(buf)
        } else {
            None
        };
        let val = self.builder.build_call(ptr, &args, "call")?;
        if !ty.results().is_empty() {
            let val = val.try_as_basic_value().expect_left("non void func");
            self.frame_push(Self::basic_value_to_frame(val, ty.results()[0])?);
            if let Some(buf) = buf {
                let mut offset = 0;
                for (i, ty) in ty.results().iter().enumerate().skip(1) {
                    let src_ptr = unsafe {
                        self.builder.build_gep(
                            self.ctx.i64_type(),
                            buf,
                            &[self.ctx.i32_type().const_int(offset as u64, false)],
                            &format!("result{}.src.ptr", i),
                        )?
                    };
                    let val = self.builder.build_load(
                        self.map_wasm_type(*ty),
                        src_ptr,
                        &format!("result{}", i),
                    )?;
                    self.frame_push(Self::basic_value_to_frame(val, *ty)?);
                    offset += ty.size();
                }
            }
        }
        Ok(())
    }

    fn visit_call_indirect(&mut self, type_index: u32, table_index: u32) -> Self::Output {
        let ty = self.types[type_index].to_owned();
        let type_index = self.types.map_type(type_index).get32();
        let val = self.frame_pop().context("call_indirect")?.get_i32()?;

        let len = self.build_get_table_len(table_index)?;
        let outofbound =
            self.builder
                .build_int_compare(IntPredicate::UGE, val, len, "table_outofbound")?;
        self.trap_if(outofbound, TrapEnum::TableOutOfBounds)?;

        let table_ptr = self.build_get_table_src(table_index)?;
        ensure!(
            self.vmctx.tables[table_index as usize].ty == RefType::FUNCREF,
            "invalid table type"
        );

        let val = self.builder.build_int_z_extend(
            val,
            self.ctx.i64_type(),
            "call_indirect.table.index64",
        )?;
        let table_item_ptr = unsafe {
            self.builder
                .build_gep(self.vmctx.funcref, table_ptr, &[val], "call_indirect.ptr")?
        };

        let table = self.vmctx.tables[table_index as usize].clone();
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
            let fail_block = self
                .ctx
                .insert_basic_block_after(self.last_block(), "call_indirect_type_mismatch");
            let this_name = format!("b{}{}", self.block_depth(), self.last_frame_name());
            let then_block = self.ctx.insert_basic_block_after(fail_block, &this_name);
            let inst = self
                .builder
                .build_conditional_branch(ty_neq, fail_block, then_block)?;
            let branch_weight = self.get_branch_weights_0_1_metadata();
            inst.set_metadata(branch_weight, self.ctx.get_kind_id("prof"))
                .unwrap();
            self.builder.position_at_end(fail_block);
            let ty_is_null = self.builder.build_int_compare(
                IntPredicate::EQ,
                table_item_ty,
                self.ctx.i32_type().const_int(u32::MAX as _, false),
                "call_indirect.is_null",
            )?;
            self.trap_if(ty_is_null, TrapEnum::IndirectCallToNull)?;
            self.build_trap(TrapEnum::BadSignature)?;
            self.builder.position_at_end(then_block);
            self.append_basic_block_to_frame(then_block);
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
        for param in ty.params().iter().rev() {
            let val = self.frame_pop().context("call_indirect")?;
            ensure!(
                *param == val.ty(),
                "call: param type mismatch: {param:?} != {:?}",
                val.ty()
            );
            let val = match val {
                FrameValue::I32(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::I64(int) => BasicMetadataValueEnum::IntValue(int),
                FrameValue::F32(float) => BasicMetadataValueEnum::FloatValue(float),
                FrameValue::F64(float) => BasicMetadataValueEnum::FloatValue(float),
                FrameValue::Ref(r) => BasicMetadataValueEnum::PointerValue(r.ptr),
                FrameValue::V128(v) => BasicMetadataValueEnum::VectorValue(v),
                _ => todo!("unimplement: v128 or ref"),
            };
            args.push(val)
        }
        if self.vmctx.cgopt.vmctx_mode == VMContextMode::FirstParam {
            args.push(vmctx.into())
        }
        args.reverse();
        let buf = if ty.results().len() > 1 {
            let array_size = ty.results().len() - 1;
            let buf = self.builder.build_array_alloca(
                self.ctx.i64_type(),
                self.ctx.i32_type().const_int(array_size as u64, false),
                "result_buffer",
            )?;
            args.push(buf.into());
            Some(buf)
        } else {
            None
        };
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
            if let Some(buf) = buf {
                let mut offset = 0;
                for (i, ty) in ty.results().iter().enumerate().skip(1) {
                    let src_ptr = unsafe {
                        self.builder.build_gep(
                            self.ctx.i64_type(),
                            buf,
                            &[self.ctx.i32_type().const_int(offset as u64, false)],
                            &format!("result{}.src.ptr", i),
                        )?
                    };
                    let val = self.builder.build_load(
                        self.map_wasm_type(*ty),
                        src_ptr,
                        &format!("result{}", i),
                    )?;
                    self.frame_push(Self::basic_value_to_frame(val, *ty)?);
                    offset += ty.size();
                }
            }
        }
        Ok(())
    }

    // TODO: return_call
    fn visit_return_call(&mut self, _function_index: u32) -> Self::Output {
        todo!("tail call")
    }

    // TODO: return_call_indirect
    fn visit_return_call_indirect(&mut self, _type_index: u32, _table_index: u32) -> Self::Output {
        todo!("return_call_indirect")
    }

    // 2.4.4. Parametric Instructions

    fn visit_drop(&mut self) -> Self::Output {
        self.frame_pop().context("drop")?;
        Ok(())
    }

    fn visit_select(&mut self) -> Self::Output {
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

    // wasm 2.0: reference_types
    fn visit_typed_select(&mut self, ty: ValType) -> Self::Output {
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
        let val = self.frame_pop().context("local.set")?;
        let local = self.get_local(local_index, val.ty())?;
        self.builder.build_store(local, val.into_val())?;
        Ok(())
    }

    fn visit_local_tee(&mut self, local_index: u32) -> Self::Output {
        let val = self.frame().last().context("local.tee")?.to_owned();
        let local = self.get_local(local_index, val.ty())?;
        self.builder.build_store(local, val.into_val())?;
        Ok(())
    }

    fn visit_global_get(&mut self, index: u32) -> Self::Output {
        match self
            .vmctx
            .globals
            .get(index as usize)
            .context("global.get")?
        {
            AOTGlobal::Const(g) => {
                let val = g.as_frame_value(self.ctx);
                self.frame_push(val);
            }
            AOTGlobal::Defined(g) => {
                let mut ptr =
                    self.build_get_current_vmctx(g.index, &format!("global{}_ptr", index))?;
                let ty = g.ty;
                if g.indirect() {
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
        let val = self.frame_pop().context("global.set")?;
        match self
            .vmctx
            .globals
            .get(index as usize)
            .context("global.get")?
        {
            AOTGlobal::Const(_) => {
                bail!("Can't set on const global")
            }
            AOTGlobal::Defined(g) => {
                ensure!(
                    g.mutable || self.current().is_init,
                    "Can't set on const global"
                );
                let mut ptr =
                    self.build_get_current_vmctx(g.index, &format!("global{}_ptr", index))?;
                let ty = g.ty;
                if g.indirect() {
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
        self.build_int_load(&memarg, false, 4, self.ctx.i32_type(), false, false)
    }

    fn visit_i64_load(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 8, self.ctx.i64_type(), false, false)
    }

    fn visit_f32_load(&mut self, memarg: MemArg) -> Self::Output {
        let ptr = self.get_memory_ptr(&memarg, 4, "f32.load.ptr", false)?;
        let val = self
            .builder
            .build_load(self.ctx.f32_type(), ptr, "f32.load")?;
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let val = Self::basic_value_to_frame(val, ValType::F32)?;
        self.frame_push(val);
        Ok(())
    }

    fn visit_f64_load(&mut self, memarg: MemArg) -> Self::Output {
        let ptr = self.get_memory_ptr(&memarg, 8, "f64.load.ptr", false)?;
        let val = self
            .builder
            .build_load(self.ctx.f64_type(), ptr, "f64.load")?;
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let val = Self::basic_value_to_frame(val, ValType::F64)?;
        self.frame_push(val);
        Ok(())
    }

    fn visit_i32_load8_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 1, self.ctx.i8_type(), true, false)
    }

    fn visit_i32_load8_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 1, self.ctx.i8_type(), false, false)
    }

    fn visit_i32_load16_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 2, self.ctx.i16_type(), true, false)
    }

    fn visit_i32_load16_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 2, self.ctx.i16_type(), false, false)
    }

    fn visit_i64_load8_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 1, self.ctx.i8_type(), true, false)
    }

    fn visit_i64_load8_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 1, self.ctx.i8_type(), false, false)
    }

    fn visit_i64_load16_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 2, self.ctx.i16_type(), true, false)
    }

    fn visit_i64_load16_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 2, self.ctx.i16_type(), false, false)
    }

    fn visit_i64_load32_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 4, self.ctx.i32_type(), true, false)
    }

    fn visit_i64_load32_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 4, self.ctx.i32_type(), false, false)
    }

    fn visit_i32_store(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, false, 4, self.ctx.i32_type(), false)
    }

    fn visit_i64_store(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 8, self.ctx.i64_type(), false)
    }

    fn visit_f32_store(&mut self, memarg: MemArg) -> Self::Output {
        let val = self.frame_pop().context("f32.store")?.get_f32()?;
        let ptr = self.get_memory_ptr(&memarg, 4, "f32.store.ptr", false)?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_f64_store(&mut self, memarg: MemArg) -> Self::Output {
        let val = self.frame_pop().context("f64.store")?.get_f64()?;
        let ptr = self.get_memory_ptr(&memarg, 8, "f64.store.ptr", false)?;
        let inst = self.builder.build_store(ptr, val)?;
        inst.set_alignment(2u32.pow(memarg.align as u32)).unwrap();
        Ok(())
    }

    fn visit_i32_store8(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, false, 1, self.ctx.i8_type(), false)
    }

    fn visit_i32_store16(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, false, 2, self.ctx.i16_type(), false)
    }

    fn visit_i64_store8(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 1, self.ctx.i8_type(), false)
    }

    fn visit_i64_store16(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 2, self.ctx.i16_type(), false)
    }

    fn visit_i64_store32(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 4, self.ctx.i32_type(), false)
    }

    fn visit_memory_size(&mut self, _mem: u32) -> Self::Output {
        let val = self.get_memory_page_num()?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_memory_grow(&mut self, mem: u32) -> Self::Output {
        ensure!(mem == 0, "don't support multi-memory");
        let size = self.frame_pop().context("memory.grow")?.get_i32()?;
        let memory_grow = *self.builtins.memory_grow.get_or_init(|| {
            let ty = [self.ptr_ty().into(), self.ctx.i32_type().into()];
            let ty = self.ctx.i32_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_memory_grow",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });
        let func = self.builder.build_call(
            memory_grow,
            &[self.get_current_vmctx_ptr()?.into(), size.into()],
            "memory.grow.old",
        )?;
        let val = func.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // 2.4.1. Numeric Instructions

    fn visit_i32_const(&mut self, value: i32) -> Self::Output {
        let val = self.ctx.i32_type().const_int(value as u64, false);
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_const(&mut self, value: i64) -> Self::Output {
        let val = self.ctx.i64_type().const_int(value as u64, false);
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // llvm will set quiet bit of the NAN
    fn visit_f32_const(&mut self, value: Ieee32) -> Self::Output {
        let value_f32 = f32::from_bits(value.bits());
        if value_f32.is_nan() {
            let val = self.ctx.i32_type().const_int(value.bits() as u64, false);
            let val = self
                .builder
                .build_bit_cast(val, self.ctx.f32_type(), "f32_const_nan")?
                .into_float_value();
            self.frame_push(FrameValue::F32(val))
        } else {
            let val = self.ctx.f32_type().const_float(value_f32 as f64);
            self.frame_push(FrameValue::F32(val));
        }
        Ok(())
    }

    fn visit_f64_const(&mut self, value: Ieee64) -> Self::Output {
        let value_f64 = f64::from_bits(value.bits());
        if value_f64.is_nan() {
            let val = self.ctx.i64_type().const_int(value.bits(), false);
            let val = self
                .builder
                .build_bit_cast(val, self.ctx.f64_type(), "f64_const_nan")?
                .into_float_value();
            self.frame_push(FrameValue::F64(val))
        } else {
            let val = self.ctx.f64_type().const_float(value_f64);
            self.frame_push(FrameValue::F64(val));
        }
        Ok(())
    }

    // 2.4.1. Numeric Instructions

    fn visit_i32_eqz(&mut self) -> Self::Output {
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
        self.build_i32_binop("i32.eq", IntPredicate::EQ)
    }

    fn visit_i32_ne(&mut self) -> Self::Output {
        self.build_i32_binop("i32.ne", IntPredicate::NE)
    }

    fn visit_i32_lt_s(&mut self) -> Self::Output {
        self.build_i32_binop("i32.lt_s", IntPredicate::SLT)
    }

    fn visit_i32_lt_u(&mut self) -> Self::Output {
        self.build_i32_binop("i32.lt_u", IntPredicate::ULT)
    }

    fn visit_i32_gt_s(&mut self) -> Self::Output {
        self.build_i32_binop("i32.gt_s", IntPredicate::SGT)
    }

    fn visit_i32_gt_u(&mut self) -> Self::Output {
        self.build_i32_binop("i32.gt_u", IntPredicate::UGT)
    }

    fn visit_i32_le_s(&mut self) -> Self::Output {
        self.build_i32_binop("i32.le_s", IntPredicate::SLE)
    }

    fn visit_i32_le_u(&mut self) -> Self::Output {
        self.build_i32_binop("i32.le_u", IntPredicate::ULE)
    }

    fn visit_i32_ge_s(&mut self) -> Self::Output {
        self.build_i32_binop("i32.ge_s", IntPredicate::SGE)
    }

    fn visit_i32_ge_u(&mut self) -> Self::Output {
        self.build_i32_binop("i32.ge_u", IntPredicate::UGE)
    }

    fn visit_i64_eqz(&mut self) -> Self::Output {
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
        self.build_i64_binop("i64.eq", IntPredicate::EQ)
    }

    fn visit_i64_ne(&mut self) -> Self::Output {
        self.build_i64_binop("i64.ne", IntPredicate::NE)
    }

    fn visit_i64_lt_s(&mut self) -> Self::Output {
        self.build_i64_binop("i64.lt_s", IntPredicate::SLT)
    }

    fn visit_i64_lt_u(&mut self) -> Self::Output {
        self.build_i64_binop("i64.lt_u", IntPredicate::ULT)
    }

    fn visit_i64_gt_s(&mut self) -> Self::Output {
        self.build_i64_binop("i64.gt_s", IntPredicate::SGT)
    }

    fn visit_i64_gt_u(&mut self) -> Self::Output {
        self.build_i64_binop("i64.gt_u", IntPredicate::UGT)
    }

    fn visit_i64_le_s(&mut self) -> Self::Output {
        self.build_i64_binop("i64.le_s", IntPredicate::SLE)
    }

    fn visit_i64_le_u(&mut self) -> Self::Output {
        self.build_i64_binop("i64.le_u", IntPredicate::ULE)
    }

    fn visit_i64_ge_s(&mut self) -> Self::Output {
        self.build_i64_binop("i64.ge_s", IntPredicate::SGE)
    }

    fn visit_i64_ge_u(&mut self) -> Self::Output {
        self.build_i64_binop("i64.ge_u", IntPredicate::UGE)
    }

    fn visit_f32_eq(&mut self) -> Self::Output {
        // Returns true if `left` == `right` and neither are NaN
        self.build_f32_binop("f32.eq", FloatPredicate::OEQ)
    }

    fn visit_f32_ne(&mut self) -> Self::Output {
        // Returns true if `left` != `right` or either is NaN
        self.build_f32_binop("f32.ne", FloatPredicate::UNE)
    }

    fn visit_f32_lt(&mut self) -> Self::Output {
        self.build_f32_binop("f32.lt", FloatPredicate::OLT)
    }

    fn visit_f32_gt(&mut self) -> Self::Output {
        self.build_f32_binop("f32.gt", FloatPredicate::OGT)
    }

    fn visit_f32_le(&mut self) -> Self::Output {
        self.build_f32_binop("f32.le", FloatPredicate::OLE)
    }

    fn visit_f32_ge(&mut self) -> Self::Output {
        self.build_f32_binop("f32.ge", FloatPredicate::OGE)
    }

    fn visit_f64_eq(&mut self) -> Self::Output {
        self.build_f64_binop("f64.eq", FloatPredicate::OEQ)
    }

    fn visit_f64_ne(&mut self) -> Self::Output {
        self.build_f64_binop("f64.ne", FloatPredicate::UNE)
    }

    fn visit_f64_lt(&mut self) -> Self::Output {
        self.build_f64_binop("f64.lt", FloatPredicate::OLT)
    }

    fn visit_f64_gt(&mut self) -> Self::Output {
        self.build_f64_binop("f64.gt", FloatPredicate::OGT)
    }

    fn visit_f64_le(&mut self) -> Self::Output {
        self.build_f64_binop("f64.le", FloatPredicate::OLE)
    }

    fn visit_f64_ge(&mut self) -> Self::Output {
        self.build_f64_binop("f64.ge", FloatPredicate::OGE)
    }

    fn visit_i32_clz(&mut self) -> Self::Output {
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
        let val2 = self.frame_pop().context("i32.add")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.add")?.get_i32()?;
        let val = self.builder.build_int_add(val1, val2, "i32.add")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_sub(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.sub")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.sub")?.get_i32()?;
        let val = self.builder.build_int_sub(val1, val2, "i32.sub")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_mul(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.mul")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.mul")?.get_i32()?;
        let val = self.builder.build_int_mul(val1, val2, "i32.mul")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_div_s(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.div_s")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.div_s")?.get_i32()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        let val2 = self.frame_pop().context("i32.div_u")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.div_u")?.get_i32()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        let val2 = self.frame_pop().context("i32.rem_s")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.rem_s")?.get_i32()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        self.append_basic_block_to_frame(then_block);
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
        let val2 = self.frame_pop().context("i32.rem_u")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.rem_u")?.get_i32()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        let val2 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val = self.builder.build_and(val1, val2, "i32.and")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_or(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.and")?.get_i32()?;
        let val = self.builder.build_or(val1, val2, "i32.or")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_xor(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.xor")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.xor")?.get_i32()?;
        let val = self.builder.build_xor(val1, val2, "i32.xor")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_shl(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.shl")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.shl")?.get_i32()?;
        let val = self.builder.build_left_shift(val1, val2, "i32.shl")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_shr_s(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.shr_s")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.shr_s")?.get_i32()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, true, "i32.shr_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_shr_u(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i32.shr_u")?.get_i32()?;
        let val1 = self.frame_pop().context("i32.shr_u")?.get_i32()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, false, "i32.shr_u")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32_rotl(&mut self) -> Self::Output {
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
        let right = self.frame_pop().context("i32.rotr")?.get_i32()?;
        let val = self.frame_pop().context("i32.rotr")?.get_i32()?;
        let const32 = self.ctx.i32_type().const_int(32, false);
        let left = self
            .builder
            .build_int_sub(const32, right, "i32.rotr.right")?; // 32 - right
        let hi = self.builder.build_left_shift(val, left, "i32.rotr.hi")?; // val << right
        let lo = self
            .builder
            .build_right_shift(val, right, false, "i32.rotr.lo")?; // val >> (32 - right)
        let val = self.builder.build_or(hi, lo, "i32.rotr")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_clz(&mut self) -> Self::Output {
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
        let val2 = self.frame_pop().context("i64.add")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.add")?.get_i64()?;
        let val = self.builder.build_int_add(val1, val2, "i64.add")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_sub(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.sub")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.sub")?.get_i64()?;
        let val = self.builder.build_int_sub(val1, val2, "i64.sub")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_mul(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.mul")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.mul")?.get_i64()?;
        let val = self.builder.build_int_mul(val1, val2, "i64.mul")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_div_s(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.div_s")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.div_s")?.get_i64()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        let val2 = self.frame_pop().context("i64.div_u")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.div_u")?.get_i64()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        let val2 = self.frame_pop().context("i64.rem_s")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.rem_s")?.get_i64()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        self.append_basic_block_to_frame(then_block);
        self.builder.position_at_end(then_block);
        let phi = self
            .builder
            .build_phi(self.ctx.i64_type(), "i64.rem_s.final")?;
        phi.add_incoming(&[
            (&self.ctx.i64_type().const_zero(), current_block),
            (&val, normal_block),
        ]);
        self.frame_push(FrameValue::I64(phi.as_basic_value().into_int_value()));
        Ok(())
    }

    fn visit_i64_rem_u(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.rem_u")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.rem_u")?.get_i64()?;
        if !self.vmctx.cgopt.disable_check_divided_by_zero {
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
        let val2 = self.frame_pop().context("i64.and")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.and")?.get_i64()?;
        let val = self.builder.build_and(val1, val2, "i64.and")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_or(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.or")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.or")?.get_i64()?;
        let val = self.builder.build_or(val1, val2, "i64.or")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_xor(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.xor")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.xor")?.get_i64()?;
        let val = self.builder.build_xor(val1, val2, "i64.xor")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_shl(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.shl")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.shl")?.get_i64()?;
        let val = self.builder.build_left_shift(val1, val2, "i64.shl")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_shr_s(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.shr_s")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.shr_s")?.get_i64()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, true, "i64.shr_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_shr_u(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64.shr_u")?.get_i64()?;
        let val1 = self.frame_pop().context("i64.shr_u")?.get_i64()?;
        let val = self
            .builder
            .build_right_shift(val1, val2, false, "i64.shr_u")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_rotl(&mut self) -> Self::Output {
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
        let right = self.frame_pop().context("i64.rotr")?.get_i64()?;
        let val = self.frame_pop().context("i64.rotr")?.get_i64()?;
        let const32 = self.ctx.i64_type().const_int(64, false);
        let left = self
            .builder
            .build_int_sub(const32, right, "i64.rotr.right")?; // 64 - right
        let hi = self.builder.build_left_shift(val, left, "i64.rotr.hi")?; // val << right
        let lo = self
            .builder
            .build_right_shift(val, right, false, "i64.rotr.lo")?; // val >> (64 - right)
        let val = self.builder.build_or(hi, lo, "i64.rotr")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_f32_abs(&mut self) -> Self::Output {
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
        let val = self.frame_pop().context("f32.neg")?.get_f32()?;
        let val = self.builder.build_float_neg(val, "f32.neg")?;
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_ceil(&mut self) -> Self::Output {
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
        let val2 = self.frame_pop().context("f32.add.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.add.lhs")?.get_f32()?;
        let val = self.builder.build_float_add(val1, val2, "f32.add")?;
        let val = self
            .check_float_nan_quite_bit(val, false, false)?
            .into_float_value();
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_sub(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f32.sub.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.sub.lhs")?.get_f32()?;
        let val = self.builder.build_float_sub(val1, val2, "f32.sub")?;
        let val = self
            .check_float_nan_quite_bit(val, false, false)?
            .into_float_value();
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_mul(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f32.mul.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.mul.lhs")?.get_f32()?;
        let val = self.builder.build_float_mul(val1, val2, "f32.mul")?;
        let val = self
            .check_float_nan_quite_bit(val, false, false)?
            .into_float_value();
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_div(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f32.div.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.div.lhs")?.get_f32()?;
        let val = self.builder.build_float_div(val1, val2, "f32.div")?;
        let val = self
            .check_float_nan_quite_bit(val, false, false)?
            .into_float_value();
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32_min(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f32.min.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.min.lhs")?.get_f32()?;
        let min = Intrinsic::find("llvm.minimum").context("llvm.minimum")?;
        let min = min
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.minimum.f32")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f32.min")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_float_value();
        let val = self.check_float_nan_quite_bit(val, false, false)?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_max(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f32.max.rhs")?.get_f32()?;
        let val1 = self.frame_pop().context("f32.max.lhs")?.get_f32()?;
        let max = Intrinsic::find("llvm.maximum").context("llvm.maximum")?;
        let max = max
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f32_type())],
            )
            .context("llvm.maximum.f32")?;
        let val = self
            .builder
            .build_call(max, &[val1.into(), val2.into()], "f32.max")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_float_value();
        let val = self.check_float_nan_quite_bit(val, false, false)?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f32_copysign(&mut self) -> Self::Output {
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
        let val = self.frame_pop().context("f64.neg")?.get_f64()?;
        let val = self.builder.build_float_neg(val, "f64.neg")?;
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_ceil(&mut self) -> Self::Output {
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
        let val2 = self.frame_pop().context("f64.add.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.add.rhs")?.get_f64()?;
        let val = self.builder.build_float_add(val1, val2, "f64.add")?;
        let val = self
            .check_float_nan_quite_bit(val, true, false)?
            .into_float_value();
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_sub(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f64.sub.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.sub.rhs")?.get_f64()?;
        let val = self.builder.build_float_sub(val1, val2, "f64.sub")?;
        let val = self
            .check_float_nan_quite_bit(val, true, false)?
            .into_float_value();
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_mul(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f64.mul.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.mul.rhs")?.get_f64()?;
        let val = self.builder.build_float_mul(val1, val2, "f64.mul")?;
        let val = self
            .check_float_nan_quite_bit(val, true, false)?
            .into_float_value();
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_div(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f64.div.lhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.div.rhs")?.get_f64()?;
        let val = self.builder.build_float_div(val1, val2, "f64.div")?;
        let val = self
            .check_float_nan_quite_bit(val, true, false)?
            .into_float_value();
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64_min(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f64.min.rhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.min.lhs")?.get_f64()?;
        let min = Intrinsic::find("llvm.minimum").context("llvm.minimum")?;
        let min = min
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.minimum.f64")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f64.min")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_float_value();
        let val = self.check_float_nan_quite_bit(val, true, false)?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_max(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("f64.max.rhs")?.get_f64()?;
        let val1 = self.frame_pop().context("f64.max.lhs")?.get_f64()?;
        let max = Intrinsic::find("llvm.maximum").context("llvm.maximum")?;
        let max = max
            .get_declaration(
                &self.module,
                &[BasicTypeEnum::FloatType(self.ctx.f64_type())],
            )
            .context("llvm.maximum.f64")?;
        let val = self
            .builder
            .build_call(max, &[val1.into(), val2.into()], "f64.max")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_float_value();
        let val = self.check_float_nan_quite_bit(val, true, false)?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    fn visit_f64_copysign(&mut self) -> Self::Output {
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
    // behavior: trap on overflow or NaN
    fn visit_i32_trunc_f32_s(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i32.trunc_f32_s")?.get_f32()?;
        let pow_2_31 = ((i32::BITS - 1) as f64).exp2(); // 2^31
        assert_eq!(pow_2_31, 2147483648.0);
        let max_val = self.ctx.f32_type().const_float(pow_2_31);
        // f32(hex(f32(-2^31)) | 0x1) = -2^31-2^8
        let min_val: f64 = -pow_2_31 - ((i32::BITS - f32::MANTISSA_DIGITS) as f64).exp2();
        assert_eq!(min_val, -2147483904.0);
        let min_val = self.ctx.f32_type().const_float(min_val);
        self.check_float_to_int(val, min_val, max_val)?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i32_type(), "i32.trunc_f32_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i32_trunc_f32_u(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i32.trunc_f32_u")?.get_f32()?;
        let max_val = self.ctx.f32_type().const_float((u32::BITS as f64).exp2()); // 2^32
        let min_val = self.ctx.f32_type().const_float(-1.0f64); // -1
        self.check_float_to_int(val, min_val, max_val)?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i32_type(),
            "i32.trunc_f32_u",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i32_trunc_f64_s(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i32.trunc_f64_s")?.get_f64()?;
        let pow_2_31 = ((i32::BITS - 1) as f64).exp2(); // 2^31
        let max_val = self.ctx.f64_type().const_float(pow_2_31); // 2^31
        let min_val = self.ctx.f64_type().const_float(-pow_2_31 - 1f64); // - (2^31 - 1)
        self.check_float_to_int(val, min_val, max_val)?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i32_type(), "i32.trunc_f64_s")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i32_trunc_f64_u(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i32.trunc_f64_u")?.get_f64()?;
        let max_val = self.ctx.f64_type().const_float((u32::BITS as f64).exp2()); // 2^32
        let min_val = self.ctx.f64_type().const_float(-1.0f64); // -1
        self.check_float_to_int(val, min_val, max_val)?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i32_type(),
            "i32.trunc_f64_u",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i64_extend_i32_s(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.extend_i32_s")?.get_i32()?;
        let val = self
            .builder
            .build_int_s_extend(val, self.ctx.i64_type(), "i64.extend_i32_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64_extend_i32_u(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.extend_i32_u")?.get_i32()?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i64_type(), "i64.extend_i32_u")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i64_trunc_f32_s(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.trunc_f32_s")?.get_f32()?;
        let pow_2_63 = ((i64::BITS - 1) as f64).exp2(); // 2^63
        assert_eq!(pow_2_63, 9223372036854775808.0);
        let max_val = self.ctx.f32_type().const_float(pow_2_63);
        let min_val: f64 = -pow_2_63 - ((i64::BITS - f32::MANTISSA_DIGITS) as f64).exp2(); // -2^63 - 2^40
        assert_eq!(min_val, -9223373136366403584.0);
        let min_val = self.ctx.f32_type().const_float(min_val);
        self.check_float_to_int(val, min_val, max_val)?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i64_type(), "i64.trunc_f32_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i64_trunc_f32_u(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.trunc_f32_u")?.get_f32()?;
        let max_val = self.ctx.f32_type().const_float((u64::BITS as f64).exp2()); // 2^64
        let min_val = self.ctx.f32_type().const_float(-1.0f64);
        self.check_float_to_int(val, min_val, max_val)?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i64_type(),
            "i64.trunc_f32_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i64_trunc_f64_s(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.trunc_f64_s")?.get_f64()?;
        let pow_2_63 = ((i64::BITS - 1) as f64).exp2(); // 2^63
        assert_eq!(pow_2_63, 9223372036854775808.0);
        let max_val = self
            .ctx
            .f64_type()
            .const_float(((i64::BITS - 1) as f64).exp2());
        let min_val: f64 = -pow_2_63 - ((i64::BITS - f64::MANTISSA_DIGITS) as f64).exp2(); // -2^63 - 2^11
        assert_eq!(min_val, -9223372036854777856.0);
        let min_val = self.ctx.f64_type().const_float(min_val);
        self.check_float_to_int(val, min_val, max_val)?;
        let val =
            self.builder
                .build_float_to_signed_int(val, self.ctx.i64_type(), "i64.trunc_f64_s")?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    // behavior: trap on overflow or NaN
    fn visit_i64_trunc_f64_u(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.trunc_f64_u")?.get_f64()?;
        let max_val = self.ctx.f64_type().const_float((u64::BITS as f64).exp2()); // 2^64
        let min_val = self.ctx.f64_type().const_float(-1.0f64); // -1
        self.check_float_to_int(val, min_val, max_val)?;
        let val = self.builder.build_float_to_unsigned_int(
            val,
            self.ctx.i64_type(),
            "i64.trunc_f64_u",
        )?;
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_f32_convert_i32_s(&mut self) -> Self::Output {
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
        let val = self.frame_pop().context("f32.demote_f64")?.get_f64()?;
        let float = self
            .builder
            .build_float_trunc(val, self.ctx.f32_type(), "f32.demote_f64")?;
        self.frame_push(FrameValue::F32(float));
        Ok(())
    }

    fn visit_f64_convert_i32_s(&mut self) -> Self::Output {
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
        let val = self.frame_pop().context("f64.promote_f32")?.get_f32()?;
        let float = self
            .builder
            .build_float_ext(val, self.ctx.f64_type(), "f64.promote_f32")?;
        self.frame_push(FrameValue::F64(float));
        Ok(())
    }

    fn visit_i32_reinterpret_f32(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i32.reinterpret_f32")?.get_f32()?;
        let val = self
            .builder
            .build_bit_cast(val, self.ctx.i32_type(), "i32.reinterpret_f32")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_i64_reinterpret_f64(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64.reinterpret_f64")?.get_f64()?;
        let val = self
            .builder
            .build_bit_cast(val, self.ctx.i64_type(), "i64.reinterpret_f64")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::I64)?);
        Ok(())
    }

    fn visit_f32_reinterpret_i32(&mut self) -> Self::Output {
        let val = self.frame_pop().context("f32.reinterpret_i32")?.get_i32()?;
        let val = self
            .builder
            .build_bit_cast(val, self.ctx.f32_type(), "f32.reinterpret_i32")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F32)?);
        Ok(())
    }

    fn visit_f64_reinterpret_i64(&mut self) -> Self::Output {
        let val = self.frame_pop().context("f64.reinterpret_i64")?.get_i64()?;
        let val = self
            .builder
            .build_bit_cast(val, self.ctx.f64_type(), "f64.reinterpret_i64")?;
        self.frame_push(Self::basic_value_to_frame(val, ValType::F64)?);
        Ok(())
    }

    // wasm 2.0 sign-extension-ops
    fn visit_i32_extend8_s(&mut self) -> Self::Output {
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
        ensure!(mem == 0, "multi memory is not supported");
        let len = self.frame_pop().context("memory.init")?.get_i32()?;
        let src_offset = self.frame_pop().context("memory.init")?.get_i32()?;
        let dst_offset = self.frame_pop().context("memory.init")?.get_i32()?;

        let data_index = if self.current().is_init || self.vmctx.cgopt.disable_dropmaps {
            self.ctx
                .i32_type()
                .const_int(data_index as u64, false)
                .into()
        } else {
            // load dropmap
            let drop_maps_array =
                self.build_get_current_vmctx(self.vmctx.dropmaps_index, "dropmaps")?;
            let arrayitem = unsafe {
                self.builder.build_gep(
                    self.ctx.i8_type(),
                    drop_maps_array,
                    &[self.ctx.i32_type().const_int(data_index as u64 / 8, false)],
                    "dropmaps_arrayitem",
                )?
            };
            let mask = 1u8 << (data_index % 8);
            let mask = self.ctx.i8_type().const_int(mask as u64, false);
            let item_value = self
                .builder
                .build_load(self.ctx.i8_type(), arrayitem, "dropmaps_values")?
                .into_int_value();
            let item_value = self.builder.build_and(item_value, mask, "dropmaps_item")?;
            let droped = self.builder.build_int_compare(
                IntPredicate::NE,
                self.ctx.i8_type().const_zero(),
                item_value,
                "dropmaps_item_is_droped",
            )?;
            // use out of bound data_index to emulate out of bound memory.init after data.drop
            self.builder.build_select(
                droped,
                self.ctx.i32_type().const_int(u32::MAX as u64, false),
                self.ctx.i32_type().const_int(data_index as u64, false),
                "data_index",
            )?
        };

        // extern "C-unwind" fn wa2x_memory_init(vmctx: *mut VMContext, data_index: u32, len: u32, src_offset: u32, dst_offset: u32)
        let memory_init = *self.builtins.memory_init.get_or_init(|| {
            let i32ty = self.ctx.i32_type().into();
            let ty = [self.ptr_ty().into(), i32ty, i32ty, i32ty, i32ty];
            let ty = self.ctx.void_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_memory_init",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });

        let vmctx = self.get_current_vmctx_ptr()?;
        self.builder.build_call(
            memory_init,
            &[
                vmctx.into(),
                data_index.into(),
                len.into(),
                src_offset.into(),
                dst_offset.into(),
            ],
            "",
        )?;
        Ok(())
    }

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_data_drop(&mut self, data_index: u32) -> Self::Output {
        if self.vmctx.cgopt.disable_dropmaps {
            log::warn!("dropmaps is disabled, but data.drop is called");
            return Ok(());
        }
        let drop_maps_array =
            self.build_get_current_vmctx(self.vmctx.dropmaps_index, "dropmaps")?;
        let arrayitem = unsafe {
            self.builder.build_gep(
                self.ctx.i8_type(),
                drop_maps_array,
                &[self.ctx.i32_type().const_int(data_index as u64 / 8, false)],
                "dropmaps_arrayitem",
            )?
        };
        let mask = 1u8 << (data_index % 8);
        let mask = self.ctx.i8_type().const_int(mask as u64, false);
        let item_value = self
            .builder
            .build_load(self.ctx.i8_type(), arrayitem, "dropmaps_item_old_value")?
            .into_int_value();
        let item_value = self
            .builder
            .build_or(item_value, mask, "dropmaps_item_new_value")?;
        self.builder.build_store(arrayitem, item_value)?;
        if self.vmctx.cgopt.enable_dropcall {
            let data_drop = *self.builtins.data_drop.get_or_init(|| {
                let ty = [self.ptr_ty().into(), self.ctx.i32_type().into()];
                let ty = self.ctx.void_type().fn_type(&ty, false);
                self.module.add_function(
                    "wa2x_data_drop",
                    ty,
                    Some(inkwell::module::Linkage::External),
                )
            });
            let vmctx = self.get_current_vmctx_ptr()?;
            let data_index = self.ctx.i32_type().const_int(data_index as u64, false);
            self.builder
                .build_call(data_drop, &[vmctx.into(), data_index.into()], "")?;
        }
        Ok(())
    }

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_memory_copy(&mut self, dst_mem: u32, src_mem: u32) -> Self::Output {
        ensure!(dst_mem == 0, "multi memory is not supported");
        ensure!(src_mem == 0, "multi memory is not supported");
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
        if self.vmctx.cgopt.memory_mode == MemoryMode::Branch
            || !self.vmctx.cgopt.enable_fast_memops
        {
            let memory_size = self.get_memory_size64()?;
            let src_end = self
                .builder
                .build_int_add(src64, size64, "memory.copy.src_end")?;
            let src_outofbound = self.builder.build_int_compare(
                IntPredicate::UGT,
                src_end,
                memory_size,
                "memory.copy.memory_outofbound_src",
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
        self.builder.build_memmove(dst_ptr, 1, src_ptr, 1, size)?;
        Ok(())
    }

    // wasm 2.0 bulk-memory-operations. required by LLVM !
    fn visit_memory_fill(&mut self, mem: u32) -> Self::Output {
        ensure!(mem == 0, "multi memory is not supported");
        let count = self.frame_pop().context("memory.fill")?.get_i32()?;
        let val = self.frame_pop().context("memory.fill")?.get_i32()?;
        let dest = self.frame_pop().context("memory.fill")?.get_i32()?;

        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i8_type(), "memory.fill.val")?;
        let count64 =
            self.builder
                .build_int_z_extend(count, self.ctx.i64_type(), "memory.fill.count64")?;
        let dst64 =
            self.builder
                .build_int_z_extend(dest, self.ctx.i64_type(), "memory.fill.dest64")?;

        let base = self.get_memory_base()?;

        if self.vmctx.cgopt.memory_mode == MemoryMode::Branch
            || !self.vmctx.cgopt.enable_fast_memops
        {
            let memory_size = self.get_memory_size64()?;
            let dst_end64 = self
                .builder
                .build_int_add(dst64, count64, "memory.fill.end")?;
            let outofbound = self.builder.build_int_compare(
                IntPredicate::UGT,
                dst_end64,
                memory_size,
                "memory_outofbound",
            )?;
            self.trap_if(outofbound, TrapEnum::MemoryOutOfBounds)?;
        }
        let dest = unsafe {
            self.builder
                .build_gep(self.ctx.i8_type(), base, &[dst64], "memory.fill.dst")?
        };
        self.builder.build_memset(dest, 1, val, count64)?;
        Ok(())
    }

    // 2.4.6. Table Instructions

    // wasm 2.0 bulk-memory-operations.
    fn visit_table_init(&mut self, elem_index: u32, table: u32) -> Self::Output {
        let len = self.frame_pop().context("table.init")?.get_i32()?;
        let src_offset = self.frame_pop().context("table.init")?.get_i32()?;
        let dst_offset = self.frame_pop().context("table.init")?.get_i32()?;

        let elem_index = if self.current().is_init || self.vmctx.cgopt.disable_dropmaps {
            self.ctx
                .i32_type()
                .const_int(elem_index as u64, false)
                .into()
        } else {
            // load dropmap
            let data_index = self.vmctx.datas.len() as u32 + elem_index;
            let drop_maps_array =
                self.build_get_current_vmctx(self.vmctx.dropmaps_index, "dropmaps")?;
            let arrayitem = unsafe {
                self.builder.build_gep(
                    self.ctx.i8_type(),
                    drop_maps_array,
                    &[self.ctx.i32_type().const_int(data_index as u64 / 8, false)],
                    "dropmaps_arrayitem",
                )?
            };
            let mask = 1u8 << (data_index % 8);
            let mask = self.ctx.i8_type().const_int(mask as u64, false);
            let item_value = self
                .builder
                .build_load(self.ctx.i8_type(), arrayitem, "dropmaps_values")?
                .into_int_value();
            let item_value = self.builder.build_and(item_value, mask, "dropmaps_item")?;
            let droped = self.builder.build_int_compare(
                IntPredicate::NE,
                self.ctx.i8_type().const_zero(),
                item_value,
                "dropmaps_item_is_droped",
            )?;
            // use out of bound elem_index to emulate out of bound table.init after elem.drop
            self.builder.build_select(
                droped,
                self.ctx.i32_type().const_int(u32::MAX as u64, false),
                self.ctx.i32_type().const_int(elem_index as u64, false),
                "elem_index",
            )?
        };

        // fn wa2x_table_init(vmctx: *mut VMContext, elem_index: u32, table: u32, len: u32, src_offset: u32, dst_offset: u32)
        let table_init = *self.builtins.table_init.get_or_init(|| {
            let i32ty = self.ctx.i32_type().into();
            let ty = [self.ptr_ty().into(), i32ty, i32ty, i32ty, i32ty, i32ty];
            let ty = self.ctx.void_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_table_init",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });

        let vmctx = self.get_current_vmctx_ptr()?;
        let table = self.ctx.i32_type().const_int(table as u64, false);
        self.builder.build_call(
            table_init,
            &[
                vmctx.into(),
                elem_index.into(),
                table.into(),
                len.into(),
                src_offset.into(),
                dst_offset.into(),
            ],
            "",
        )?;
        Ok(())
    }

    // wasm 2.0 bulk-memory-operations.
    fn visit_elem_drop(&mut self, elem_index: u32) -> Self::Output {
        if self.vmctx.cgopt.disable_dropmaps {
            log::warn!("dropmaps is disabled, but elem.drop is called");
            return Ok(());
        }
        let data_index = self.vmctx.datas.len() as u32 + elem_index;
        let drop_maps_array =
            self.build_get_current_vmctx(self.vmctx.dropmaps_index, "dropmaps")?;
        let arrayitem = unsafe {
            self.builder.build_gep(
                self.ctx.i8_type(),
                drop_maps_array,
                &[self.ctx.i32_type().const_int(data_index as u64 / 8, false)],
                "dropmaps_arrayitem",
            )?
        };
        let mask = 1u8 << (data_index % 8);
        let mask = self.ctx.i8_type().const_int(mask as u64, false);
        let item_value = self
            .builder
            .build_load(self.ctx.i8_type(), arrayitem, "dropmaps_item_old_value")?
            .into_int_value();
        let item_value = self
            .builder
            .build_or(item_value, mask, "dropmaps_item_new_value")?;
        self.builder.build_store(arrayitem, item_value)?;

        if self.vmctx.cgopt.enable_dropcall {
            let elem_drop = *self.builtins.elem_drop.get_or_init(|| {
                let ty = [self.ptr_ty().into(), self.ctx.i32_type().into()];
                let ty = self.ctx.void_type().fn_type(&ty, false);
                self.module.add_function(
                    "wa2x_elem_drop",
                    ty,
                    Some(inkwell::module::Linkage::External),
                )
            });
            let vmctx = self.get_current_vmctx_ptr()?;
            let elem_index = self.ctx.i32_type().const_int(elem_index as u64, false);
            self.builder
                .build_call(elem_drop, &[vmctx.into(), elem_index.into()], "")?;
        }
        Ok(())
    }

    // wasm 2.0 bulk-memory-operations.
    fn visit_table_copy(&mut self, dst_table: u32, src_table: u32) -> Self::Output {
        let size = self.frame_pop().context("table.copy.size")?.get_i32()?;
        let src = self.frame_pop().context("table.copy.src")?.get_i32()?;
        let dst = self.frame_pop().context("table.copy.dst")?.get_i32()?;

        let size64 =
            self.builder
                .build_int_z_extend(size, self.ctx.i64_type(), "table.copy.size64")?;
        let src64 =
            self.builder
                .build_int_z_extend(src, self.ctx.i64_type(), "table.copy.src64")?;
        let dst64 =
            self.builder
                .build_int_z_extend(dst, self.ctx.i64_type(), "table.copy.dst64")?;

        let src_len = self.build_get_table_len(src_table)?;
        let dst_len = self.build_get_table_len(dst_table)?;
        let src_len64 = self.builder.build_int_z_extend(
            src_len,
            self.ctx.i64_type(),
            &format!("table{}_len64", src_table),
        )?;
        let dst_len64 = self.builder.build_int_z_extend(
            dst_len,
            self.ctx.i64_type(),
            &format!("table{}_len64", dst_table),
        )?;

        let src_end64 = self
            .builder
            .build_int_add(src64, size64, "table.copy.src_end")?;
        let src_outofbound = self.builder.build_int_compare(
            IntPredicate::UGT,
            src_end64,
            src_len64,
            "table.copy.table_outofbound_src",
        )?;
        self.trap_if(src_outofbound, TrapEnum::TableOutOfBounds)?;
        let dst_end64 = self
            .builder
            .build_int_add(dst64, size64, "table.copy.dst_end")?;
        let outofbound = self.builder.build_int_compare(
            IntPredicate::UGT,
            dst_end64,
            dst_len64,
            "table.copy.table_outofbound_dst",
        )?;
        self.trap_if(outofbound, TrapEnum::TableOutOfBounds)?;

        let src_table_ptr = self.build_get_table_src(src_table)?;
        let dst_table_ptr = self.build_get_table_src(dst_table)?;

        let src_ty = self.vmctx.tables[src_table as usize].ty;
        let dst_ty = self.vmctx.tables[dst_table as usize].ty;
        ensure!(
            src_ty == dst_ty,
            "table.copy: src and dst table must have the same element type"
        );

        let (src_ptr, dst_ptr, len) = match src_ty {
            RefType::FUNCREF => {
                let src_ptr = unsafe {
                    self.builder.build_gep(
                        self.vmctx.funcref,
                        src_table_ptr,
                        &[src64],
                        "table.copy.src",
                    )?
                };
                let dst_ptr = unsafe {
                    self.builder.build_gep(
                        self.vmctx.funcref,
                        dst_table_ptr,
                        &[dst64],
                        "table.copy.dst",
                    )?
                };
                let len = self.builder.build_int_mul(
                    size64,
                    self.ctx
                        .i64_type()
                        .const_int(self.vmctx.cgopt.pointer_width.funcref_size() as u64, false),
                    "table.copy.len",
                )?;
                (src_ptr, dst_ptr, len)
            }
            RefType::EXTERNREF => {
                let src_ptr = unsafe {
                    self.builder.build_gep(
                        self.ctx.ptr_type(AddressSpace::default()),
                        src_table_ptr,
                        &[src64],
                        "table.copy.src",
                    )?
                };
                let dst_ptr = unsafe {
                    self.builder.build_gep(
                        self.ctx.ptr_type(AddressSpace::default()),
                        dst_table_ptr,
                        &[dst64],
                        "table.copy.dst",
                    )?
                };
                let len = self.builder.build_int_mul(
                    size64,
                    self.ctx
                        .i64_type()
                        .const_int(self.vmctx.cgopt.pointer_width.size() as u64, false),
                    "table.copy.len",
                )?;
                (src_ptr, dst_ptr, len)
            }
            _ => bail!("unsupported table element type: {:?}", src_ty),
        };

        self.builder.build_memmove(
            dst_ptr,
            self.vmctx.cgopt.pointer_width.align(),
            src_ptr,
            self.vmctx.cgopt.pointer_width.align(),
            len,
        )?;
        Ok(())
    }

    // 4.4.2. Reference Instructions

    // wasm 2.0 reference_types
    fn visit_ref_null(&mut self, hty: HeapType) -> Self::Output {
        ensure!(
            matches!(hty, HeapType::FUNC | HeapType::EXTERN),
            "only support Funcref and Externref"
        );
        let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
        let ty = RefType::new(true, hty).expect("wrong heap type");
        self.frame_push(FrameValue::Ref(RefValue::new(ty, null)));
        Ok(())
    }

    // wasm 2.0 reference_types
    fn visit_ref_is_null(&mut self) -> Self::Output {
        let val = self.frame_pop().context("ref.is_null")?.get_ref()?;
        let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
        let val = self
            .builder
            .build_int_compare(IntPredicate::EQ, val.ptr, null, "ref.is_null")?;
        let val = self
            .builder
            .build_int_z_extend(val, self.ctx.i32_type(), "i1toi32")?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    // wasm 2.0 reference_types
    // TODO: ref.func
    fn visit_ref_func(&mut self, function_index: u32) -> Self::Output {
        if !self.vmctx.cgopt.enable_funcref {
            bail!("ref.func is not supported, pass --enable-funcref to enable it");
        }
        if (function_index as usize) < self.vmctx.import_funcs.len() {
            let import_func = self.vmctx.import_funcs[function_index as usize].clone();
            if import_func.linkage == Linkage::FuncRef {}
        }
        // create a new table and elem, then map this op to table.get
        todo!("ref_func")
    }

    // wasm 2.0 reference_types
    fn visit_table_fill(&mut self, table: u32) -> Self::Output {
        let count = self.frame_pop().context("table.fill")?.get_i32()?;
        let val = self.frame_pop().context("table.fill")?.get_ref()?;
        let dest = self.frame_pop().context("table.fill")?.get_i32()?;
        let count64 =
            self.builder
                .build_int_z_extend(count, self.ctx.i64_type(), "table.fill.count64")?;
        let dst64 =
            self.builder
                .build_int_z_extend(dest, self.ctx.i64_type(), "table.fill.dest64")?;
        let len = self.build_get_table_len(table)?;
        let table_ptr = self.build_get_table_src(table)?;
        let len64 = self.builder.build_int_z_extend(
            len,
            self.ctx.i64_type(),
            &format!("table{}_len64", table),
        )?;
        let dst_end64 = self
            .builder
            .build_int_add(dst64, count64, "table.fill.dstend")?;
        let inbound = self.builder.build_int_compare(
            IntPredicate::ULE,
            dst_end64,
            len64,
            "table_outofbound",
        )?;

        // a sample code that store i32 instead of table item
        // begin:
        //   %dstend = add nsw i64 %dst, %count
        //   %inbound = icmp ule i64 %dstend, %size
        //   br i1 %inbound, label %check_sucess, label %check_fail
        // check_sucess:                                        ; preds = %begin
        //   %doloop = icmp ugt i64 %dstend, %dst
        //   br i1 %doloop, label %doloop, label %then
        // check_fail:                                         ; preds = %begin
        //   tail call void @llvm.trap()
        //   unreachable
        // loop:                                               ; preds = %check_sucess, %loop
        //   %idx.now = phi i64 [ %idx.next, %loop ], [ %dst, %check_sucess ]
        //   %ptr.now = getelementptr inbounds i32, ptr %ptr, i64 %idx.now
        //   store i32 %val, ptr %ptr.now, align 4, !tbaa !5
        //   %idx.next = add nsw i64 %idx.now, 1
        //   %cont = icmp ult i64 %idx.next, %dstend
        //   br i1 %cont, label %loop, label %then, !llvm.loop !9
        // then:                                               ; preds = %check
        let begin_block = self.last_block();
        let check_sucess_block = self
            .ctx
            .insert_basic_block_after(begin_block, "check_sucess");
        let check_fail_block = self
            .ctx
            .insert_basic_block_after(check_sucess_block, "check_fail");
        let loop_block = self.ctx.insert_basic_block_after(check_fail_block, "loop");
        let this_name = format!("b{}{}", self.block_depth(), self.last_frame_name());
        let then_block = self
            .ctx
            .insert_basic_block_after(check_fail_block, &this_name);
        self.append_basic_block_to_frame(then_block);

        self.builder
            .build_conditional_branch(inbound, check_sucess_block, check_fail_block)?;
        self.builder.position_at_end(check_fail_block);
        self.build_trap(TrapEnum::TableOutOfBounds)?;
        self.builder.position_at_end(check_sucess_block);
        let doloop =
            self.builder
                .build_int_compare(IntPredicate::UGT, dst_end64, dst64, "doloop")?;
        self.builder
            .build_conditional_branch(doloop, loop_block, then_block)?;
        self.builder.position_at_end(loop_block);
        let mut idx_next_block = loop_block;

        let idx_now = self.builder.build_phi(self.ctx.i64_type(), "idx_now")?;
        idx_now.add_incoming(&[(&dst64, check_sucess_block)]);
        let idx_now_int = idx_now.as_basic_value().into_int_value();
        match val.ty {
            RefType::FUNCREF => {
                let table_item_ptr = unsafe {
                    self.builder.build_gep(
                        self.vmctx.funcref,
                        table_ptr,
                        &[idx_now_int],
                        "table.item.ptr",
                    )?
                };
                let set_null_block = self
                    .ctx
                    .insert_basic_block_after(self.last_block(), "set_null");
                let memcpy_block = self.ctx.insert_basic_block_after(set_null_block, "memcpy");
                let loop_then_block = self.ctx.insert_basic_block_after(memcpy_block, "loop_then");
                let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
                let is_null =
                    self.builder
                        .build_int_compare(IntPredicate::EQ, val.ptr, null, "is_null")?;
                self.builder
                    .build_conditional_branch(is_null, set_null_block, memcpy_block)?;
                // null block
                self.builder.position_at_end(set_null_block);
                let native_call_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_NATIVE_CALL,
                    "native_call.ptr",
                )?;
                self.builder.build_store(native_call_ptr, null)?;
                let vmctx_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_VMCTX,
                    "vmctx.ptr",
                )?;
                self.builder.build_store(vmctx_ptr, null)?;
                let type_index_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_TYPE_INDEX,
                    "type_index.ptr",
                )?;
                let u32max = self.ctx.i32_type().const_int(u32::MAX as u64, false);
                self.builder.build_store(type_index_ptr, u32max)?;
                let caller_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_CALLER,
                    "caller.ptr",
                )?;
                self.builder.build_store(caller_ptr, null)?;
                self.builder.build_unconditional_branch(loop_then_block)?;
                // memcpy block
                self.builder.position_at_end(memcpy_block);
                self.builder.build_memcpy(
                    table_item_ptr,
                    self.vmctx.cgopt.pointer_width.align(),
                    val.ptr,
                    self.vmctx.cgopt.pointer_width.align(),
                    self.ctx
                        .i32_type()
                        .const_int(self.vmctx.cgopt.pointer_width.funcref_size() as _, false),
                )?;
                self.builder.build_unconditional_branch(loop_then_block)?;
                self.builder.position_at_end(loop_then_block);
                idx_next_block = loop_then_block;
            }
            RefType::EXTERNREF => {
                let table_item_ptr = unsafe {
                    self.builder.build_gep(
                        self.ctx.ptr_type(AddressSpace::default()),
                        table_ptr,
                        &[idx_now_int],
                        "table.get.ptr",
                    )?
                };
                self.builder.build_store(table_item_ptr, val.ptr)?;
            }
            _ => bail!("unsupported ref type: {:?}", val.ty),
        }
        let idx_next = self.builder.build_int_add(
            idx_now_int,
            self.ctx.i64_type().const_int(1, false),
            "idx_next",
        )?;
        idx_now.add_incoming(&[(&idx_next, idx_next_block)]);
        let count =
            self.builder
                .build_int_compare(IntPredicate::ULT, idx_next, dst_end64, "cont")?;
        self.builder
            .build_conditional_branch(count, loop_block, then_block)?;

        self.builder.position_at_end(then_block);
        Ok(())
    }

    // wasm 2.0 reference_types
    // FIXME: the pointer is not volatile. we should use a inmutable pointer like ref.func.
    fn visit_table_get(&mut self, table: u32) -> Self::Output {
        let index = self.frame_pop().context("table.get")?.get_i32()?;

        let len = self.build_get_table_len(table)?;
        let outofbound =
            self.builder
                .build_int_compare(IntPredicate::UGE, index, len, "table_outofbound")?;
        self.trap_if(outofbound, TrapEnum::TableOutOfBounds)?;

        let table_ptr = self.build_get_table_src(table)?;

        let index =
            self.builder
                .build_int_z_extend(index, self.ctx.i64_type(), "table.get.index64")?;
        let table_ty = self.vmctx.tables[table as usize].ty;
        let val = if table_ty == RefType::FUNCREF {
            if !self.vmctx.cgopt.enable_funcref {
                bail!("table.get for funcref table is not supported, pass --enable-funcref to enable it");
            }
            let table_item_ptr = unsafe {
                self.builder
                    .build_gep(self.vmctx.funcref, table_ptr, &[index], "table.get.ptr")?
            };
            let func_ptr = self.builder.build_struct_gep(
                self.vmctx.funcref,
                table_item_ptr,
                VMFUNCREF_NATIVE_CALL,
                "table.get.native_call.ptr",
            )?;
            let function_pointer = self
                .builder
                .build_load(self.ptr_ty(), func_ptr, "table.get.native_call")?
                .into_pointer_value();
            let table_item_ptr = if self.vmctx.tables[table as usize].immutable {
                table_item_ptr
            } else {
                let caller_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_CALLER,
                    "table.get.caller.ptr",
                )?;
                let offset_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_OFFSET,
                    "table.get.offset.ptr",
                )?;
                let caller = self
                    .builder
                    .build_load(self.ptr_ty(), func_ptr, "table.get.caller")?
                    .into_pointer_value();
                let offset = self
                    .builder
                    .build_load(self.ctx.i32_type(), func_ptr, "table.get.native_call")?
                    .into_int_value();
                unsafe {
                    self.builder.build_gep(
                        self.ctx.i8_type(),
                        caller,
                        &[offset],
                        "stable_address",
                    )?
                }
            };
            let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
            let func_is_null = self.builder.build_int_compare(
                IntPredicate::EQ,
                function_pointer,
                null,
                "ref.is_null",
            )?;
            self.builder
                .build_select(func_is_null, null, table_item_ptr, "table.get")?
                .into_pointer_value()
        } else {
            let ptr = unsafe {
                self.builder.build_gep(
                    self.ctx.ptr_type(AddressSpace::default()),
                    table_ptr,
                    &[index],
                    "table.get.ptr",
                )?
            };
            self.builder
                .build_load(self.ctx.ptr_type(AddressSpace::default()), ptr, "table.get")?
                .into_pointer_value()
        };
        self.frame_push(FrameValue::Ref(RefValue::new(table_ty, val)));
        Ok(())
    }

    // wasm 2.0 reference_types
    fn visit_table_set(&mut self, table: u32) -> Self::Output {
        let val = self.frame_pop().context("table.set")?.get_ref()?;
        let index = self.frame_pop().context("table.set")?.get_i32()?;

        let len = self.build_get_table_len(table)?;
        let outofbound =
            self.builder
                .build_int_compare(IntPredicate::UGE, index, len, "table_outofbound")?;
        self.trap_if(outofbound, TrapEnum::TableOutOfBounds)?;

        let table_ptr = self.build_get_table_src(table)?;

        let index =
            self.builder
                .build_int_z_extend(index, self.ctx.i64_type(), "table.get.index64")?;
        match val.ty {
            RefType::FUNCREF => {
                let table_item_ptr = unsafe {
                    self.builder.build_gep(
                        self.vmctx.funcref,
                        table_ptr,
                        &[index],
                        "table.get.ptr",
                    )?
                };
                let set_null_block = self
                    .ctx
                    .insert_basic_block_after(self.last_block(), "set_null");
                let memcpy_block = self.ctx.insert_basic_block_after(set_null_block, "memcpy");
                let then_name = format!(
                    "b{}{}",
                    self.current().block_depth() - 1,
                    self.last_frame_name()
                );
                let then_block = self.ctx.insert_basic_block_after(memcpy_block, &then_name);

                let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
                let is_null =
                    self.builder
                        .build_int_compare(IntPredicate::EQ, val.ptr, null, "is_null")?;
                self.builder
                    .build_conditional_branch(is_null, set_null_block, memcpy_block)?;
                // null block
                self.builder.position_at_end(set_null_block);
                let native_call_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_NATIVE_CALL,
                    "native_call.ptr",
                )?;
                self.builder.build_store(native_call_ptr, null)?;
                let vmctx_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_VMCTX,
                    "vmctx.ptr",
                )?;
                self.builder.build_store(vmctx_ptr, null)?;
                let type_index_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_TYPE_INDEX,
                    "type_index.ptr",
                )?;
                let u32max = self.ctx.i32_type().const_int(u32::MAX as u64, false);
                self.builder.build_store(type_index_ptr, u32max)?;
                let caller_ptr = self.builder.build_struct_gep(
                    self.vmctx.funcref,
                    table_item_ptr,
                    VMFUNCREF_CALLER,
                    "caller.ptr",
                )?;
                self.builder.build_store(caller_ptr, null)?;
                self.builder.build_unconditional_branch(then_block)?;

                // memcpy block
                self.builder.position_at_end(memcpy_block);
                self.builder.build_memcpy(
                    table_item_ptr,
                    self.vmctx.cgopt.pointer_width.align(),
                    val.ptr,
                    self.vmctx.cgopt.pointer_width.align(),
                    self.ctx
                        .i32_type()
                        .const_int(self.vmctx.cgopt.pointer_width.funcref_size() as _, false),
                )?;
                self.builder.build_unconditional_branch(then_block)?;

                self.builder.position_at_end(then_block);
                self.append_basic_block_to_frame(then_block);
            }
            RefType::EXTERNREF => {
                let table_item_ptr = unsafe {
                    self.builder.build_gep(
                        self.ctx.ptr_type(AddressSpace::default()),
                        table_ptr,
                        &[index],
                        "table.get.ptr",
                    )?
                };
                self.builder.build_store(table_item_ptr, val.ptr)?;
            }
            _ => bail!("unsupported ref type: {:?}", val.ty),
        }
        Ok(())
    }

    // wasm 2.0 reference_types
    fn visit_table_grow(&mut self, table: u32) -> Self::Output {
        if !self.vmctx.tables[table as usize].indirect {
            if !self.vmctx.cgopt.enable_funcref {
                bail!("table.grow is not supported, pass --enable-funcref to enable it");
            } else {
                log::warn!("call table.grow on non-indirect table");
            }
        }
        let size = self.frame_pop().context("table.grow")?.get_i32()?;
        let init = self.frame_pop().context("table.grow")?.get_ref()?;
        let table_grow = *self.builtins.table_grow.get_or_init(|| {
            let ty = [
                self.ptr_ty().into(),
                self.ctx.i32_type().into(),
                self.ctx.i32_type().into(),
                self.ctx.ptr_type(AddressSpace::default()).into(),
            ];
            let ty = self.ctx.i32_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_table_grow",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });
        let table = self.ctx.i32_type().const_int(table as u64, false);
        let func = self.builder.build_call(
            table_grow,
            &[
                self.get_current_vmctx_ptr()?.into(),
                table.into(),
                size.into(),
                init.ptr.into(),
            ],
            "table.grow.old",
        )?;
        let val = func.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    // wasm 2.0 reference_types
    fn visit_table_size(&mut self, table: u32) -> Self::Output {
        let len = self.build_get_table_len(table)?;
        self.frame_push(FrameValue::I32(len));
        Ok(())
    }

    // typed function references
    // TODO: call_ref
    fn visit_call_ref(&mut self, _type_index: u32) -> Self::Output {
        todo!()
    }

    // typed function references + tail call
    // TODO: return_call_ref
    fn visit_return_call_ref(&mut self, _type_index: u32) -> Self::Output {
        todo!()
    }

    // typed function references
    fn visit_ref_as_non_null(&mut self) -> Self::Output {
        let val = self.frame_pop().context("ref.as_non_null")?.get_ref()?;
        let ty = RefType::new(false, val.ty.heap_type()).unwrap();
        let ptr = val.ptr;
        ensure!(val.ty.is_nullable());
        let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
        let is_null = self
            .builder
            .build_int_compare(IntPredicate::EQ, ptr, null, "ref.is_null")?;
        self.trap_if(is_null, TrapEnum::NullReference)?;
        self.frame_push(FrameValue::Ref(RefValue::new(ty, ptr)));
        Ok(())
    }

    // typed function references
    // TODO: br_on_null
    fn visit_br_on_null(&mut self, relative_depth: u32) -> Self::Output {
        let val = self.frame_pop().context("ref.as_non_null")?.get_ref()?;
        let ty = RefType::new(false, val.ty.heap_type()).unwrap();
        let ptr = val.ptr;
        ensure!(val.ty.is_nullable());
        let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
        let is_null = self
            .builder
            .build_int_compare(IntPredicate::EQ, ptr, null, "ref.is_null")?;
        todo!()
    }

    // typed function references
    // TODO: br_on_non_null
    fn visit_br_on_non_null(&mut self, relative_depth: u32) -> Self::Output {
        let val = self.frame_pop().context("ref.as_non_null")?.get_ref()?;
        let ty = RefType::new(false, val.ty.heap_type()).unwrap();
        let ptr = val.ptr;
        ensure!(val.ty.is_nullable());
        let null = self.ctx.ptr_type(AddressSpace::default()).const_null();
        let non_null = self
            .builder
            .build_int_compare(IntPredicate::NE, ptr, null, "non_null")?;
        todo!()
    }

    // threads proposal
    fn visit_memory_atomic_notify(&mut self, memarg: MemArg) -> Self::Output {
        let count = self
            .frame_pop()
            .context("memory.atomic.notify")?
            .get_i32()?;
        let addr = self.get_memory_ptr(&memarg, 4, "memory.atomic.notify.addr", true)?;
        if self.vmctx.cgopt.memory_mode == MemoryMode::Hardware {
            // do hardware bound check
            let _ = self
                .builder
                .build_load(self.ctx.i32_type(), addr, "dummy_load")?;
            self.set_last_instruction_atomic(AtomicOrdering::Acquire)?;
        }
        // fn wa2x_atomic_notify(vmctx: *mut VMContext, addr: *const u32, count: u32) -> u32
        let atomic_notify = *self.builtins.atomic_notify.get_or_init(|| {
            let ty = [
                self.ptr_ty().into(),
                self.ptr_ty().into(),
                self.ctx.i32_type().into(),
            ];
            let ty = self.ctx.i32_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_atomic_notify",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });
        let vmctx = self.get_current_vmctx_ptr()?;
        let func = self.builder.build_call(
            atomic_notify,
            &[vmctx.into(), addr.into(), count.into()],
            "memory.atomic.notify",
        )?;
        let val = func.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_memory_atomic_wait32(&mut self, memarg: MemArg) -> Self::Output {
        let timeout = self
            .frame_pop()
            .context("memory.atomic.wait32")?
            .get_i64()?;
        let expected = self
            .frame_pop()
            .context("memory.atomic.wait32")?
            .get_i32()?;
        let addr = self.get_memory_ptr(&memarg, 4, "memory.atomic.notify.addr", true)?;
        if self.vmctx.cgopt.memory_mode == MemoryMode::Hardware {
            // do hardware bound check
            // without this, the outofbound will happend in atomic_wait, then unwind will deallocate the memory
            let _ = self
                .builder
                .build_load(self.ctx.i32_type(), addr, "dummy_load")?;
            self.set_last_instruction_atomic(AtomicOrdering::Acquire)?;
        }
        // fn wa2x_atomic_wait32(vmctx: *mut VMContext, addr: *const u32, expected: u32, timeout: i64) -> u32
        let atomic_wait32 = *self.builtins.atomic_wait32.get_or_init(|| {
            let ty = [
                self.ptr_ty().into(),
                self.ptr_ty().into(),
                self.ctx.i32_type().into(),
                self.ctx.i64_type().into(),
            ];
            let ty = self.ctx.i32_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_atomic_wait32",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });
        let vmctx = self.get_current_vmctx_ptr()?;
        let func = self.builder.build_call(
            atomic_wait32,
            &[vmctx.into(), addr.into(), expected.into(), timeout.into()],
            "memory.atomic.notify",
        )?;
        let val = func.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_memory_atomic_wait64(&mut self, memarg: MemArg) -> Self::Output {
        let timeout = self
            .frame_pop()
            .context("memory.atomic.wait64")?
            .get_i64()?;
        let expected = self
            .frame_pop()
            .context("memory.atomic.wait64")?
            .get_i64()?;
        let addr = self.get_memory_ptr(&memarg, 4, "memory.atomic.notify.addr", true)?;
        if self.vmctx.cgopt.memory_mode == MemoryMode::Hardware {
            // do hardware bound check
            let _ = self
                .builder
                .build_load(self.ctx.i32_type(), addr, "dummy_load")?;
            self.set_last_instruction_atomic(AtomicOrdering::Acquire)?;
        }
        // fn wa2x_atomic_wait64(vmctx: *mut VMContext, addr: *const u64, expected: u64, timeout: i64) -> u32
        let atomic_wait64 = *self.builtins.atomic_wait64.get_or_init(|| {
            let ty = [
                self.ptr_ty().into(),
                self.ptr_ty().into(),
                self.ctx.i64_type().into(),
                self.ctx.i64_type().into(),
            ];
            let ty = self.ctx.i32_type().fn_type(&ty, false);
            self.module.add_function(
                "wa2x_atomic_wait64",
                ty,
                Some(inkwell::module::Linkage::External),
            )
        });
        let vmctx = self.get_current_vmctx_ptr()?;
        let func = self.builder.build_call(
            atomic_wait64,
            &[vmctx.into(), addr.into(), expected.into(), timeout.into()],
            "memory.atomic.notify",
        )?;
        let val = func.try_as_basic_value().expect_left("non void func");
        self.frame_push(Self::basic_value_to_frame(val, ValType::I32)?);
        Ok(())
    }

    fn visit_atomic_fence(&mut self) -> Self::Output {
        self.builder
            .build_fence(AtomicOrdering::SequentiallyConsistent, 0, "")?;
        Ok(())
    }

    fn visit_i32_atomic_load(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 4, self.ctx.i32_type(), false, true)
    }

    fn visit_i64_atomic_load(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 8, self.ctx.i64_type(), false, true)
    }

    fn visit_i32_atomic_load8_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 1, self.ctx.i8_type(), false, true)
    }

    fn visit_i32_atomic_load16_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, false, 2, self.ctx.i16_type(), false, true)
    }

    fn visit_i64_atomic_load8_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 1, self.ctx.i8_type(), false, true)
    }

    fn visit_i64_atomic_load16_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 2, self.ctx.i16_type(), false, true)
    }

    fn visit_i64_atomic_load32_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_load(&memarg, true, 4, self.ctx.i32_type(), false, true)
    }

    fn visit_i32_atomic_store(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, false, 4, self.ctx.i32_type(), true)
    }

    fn visit_i64_atomic_store(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 8, self.ctx.i64_type(), true)
    }

    fn visit_i32_atomic_store8(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, false, 1, self.ctx.i8_type(), true)
    }

    fn visit_i32_atomic_store16(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, false, 2, self.ctx.i16_type(), true)
    }

    fn visit_i64_atomic_store8(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 1, self.ctx.i8_type(), true)
    }

    fn visit_i64_atomic_store16(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 2, self.ctx.i16_type(), true)
    }

    fn visit_i64_atomic_store32(&mut self, memarg: MemArg) -> Self::Output {
        self.build_int_store(&memarg, true, 4, self.ctx.i32_type(), true)
    }

    fn visit_i32_atomic_rmw_add(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_add(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_add_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_add_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_add_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_add_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_add_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Add, true, 4, self.ctx.i32_type())
    }

    fn visit_i32_atomic_rmw_sub(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_sub(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_sub_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_sub_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_sub_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_sub_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_sub_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Sub, true, 4, self.ctx.i32_type())
    }

    fn visit_i32_atomic_rmw_and(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_and(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_and_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_and_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_and_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_and_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_and_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::And, true, 4, self.ctx.i32_type())
    }

    fn visit_i32_atomic_rmw_or(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_or(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_or_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_or_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_or_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_or_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_or_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Or, true, 4, self.ctx.i32_type())
    }

    fn visit_i32_atomic_rmw_xor(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_xor(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_xor_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_xor_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_xor_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_xor_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_xor_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xor, true, 4, self.ctx.i32_type())
    }

    fn visit_i32_atomic_rmw_xchg(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_xchg(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_xchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_xchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_xchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_xchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_xchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_rmw(&memarg, AtomicRMWBinOp::Xchg, true, 4, self.ctx.i32_type())
    }

    fn visit_i32_atomic_rmw_cmpxchg(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, false, 4, self.ctx.i32_type())
    }

    fn visit_i64_atomic_rmw_cmpxchg(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, true, 8, self.ctx.i64_type())
    }

    fn visit_i32_atomic_rmw8_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, false, 1, self.ctx.i8_type())
    }

    fn visit_i32_atomic_rmw16_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, false, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw8_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, true, 1, self.ctx.i8_type())
    }

    fn visit_i64_atomic_rmw16_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, true, 2, self.ctx.i16_type())
    }

    fn visit_i64_atomic_rmw32_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_atomic_cmpxchg(&memarg, true, 4, self.ctx.i32_type())
    }

    // shared-everything threads proposal
    fn visit_global_atomic_get(&mut self, ordering: Ordering, global_index: u32) -> Self::Output {
        self.visit_global_get(global_index)?;
        let ordering = match ordering {
            Ordering::AcqRel => AtomicOrdering::AcquireRelease,
            Ordering::SeqCst => AtomicOrdering::SequentiallyConsistent,
        };
        self.set_last_instruction_atomic(ordering)?;
        Ok(())
    }

    fn visit_global_atomic_set(&mut self, ordering: Ordering, global_index: u32) -> Self::Output {
        self.visit_global_set(global_index)?;
        let ordering = match ordering {
            Ordering::AcqRel => AtomicOrdering::AcquireRelease,
            Ordering::SeqCst => AtomicOrdering::SequentiallyConsistent,
        };
        self.set_last_instruction_atomic(ordering)?;
        Ok(())
    }

    fn visit_global_atomic_rmw_add(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        self.build_global_atomic_rmw(AtomicRMWBinOp::Add, ordering, global_index)
    }

    fn visit_global_atomic_rmw_sub(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        self.build_global_atomic_rmw(AtomicRMWBinOp::Sub, ordering, global_index)
    }

    fn visit_global_atomic_rmw_and(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        self.build_global_atomic_rmw(AtomicRMWBinOp::And, ordering, global_index)
    }

    fn visit_global_atomic_rmw_or(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        self.build_global_atomic_rmw(AtomicRMWBinOp::Or, ordering, global_index)
    }

    fn visit_global_atomic_rmw_xor(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        self.build_global_atomic_rmw(AtomicRMWBinOp::Xor, ordering, global_index)
    }

    fn visit_global_atomic_rmw_xchg(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        self.build_global_atomic_rmw(AtomicRMWBinOp::Xchg, ordering, global_index)
    }

    fn visit_global_atomic_rmw_cmpxchg(
        &mut self,
        ordering: Ordering,
        global_index: u32,
    ) -> Self::Output {
        let replacement = self.frame_pop().context("atomic.cmpxchg.replacement")?;
        let expected = self.frame_pop().context("atomic.cmpxchg.expected")?;
        match self
            .vmctx
            .globals
            .get(global_index as usize)
            .context("global.atomic.cmpxchg")?
        {
            AOTGlobal::Const(_) => {
                bail!("global.atomic.cmpxchg on const global {}", global_index)
            }
            AOTGlobal::Defined(g) => {
                ensure!(g.mutable, "global.atomic.cmpxchg on const global");
                let mut ptr =
                    self.build_get_current_vmctx(g.index, &format!("global{}_ptr", global_index))?;
                let ty = g.ty;
                let replacement = match ty {
                    ValType::I32 => replacement.get_i32()?,
                    ValType::I64 => replacement.get_i64()?,
                    _ => bail!("unsupported type for global.atomic.cmpxchg: {:?}", ty),
                };
                let expected = match ty {
                    ValType::I32 => expected.get_i32()?,
                    ValType::I64 => expected.get_i64()?,
                    _ => bail!("unsupported type for global.atomic.cmpxchg: {:?}", ty),
                };
                if g.indirect() {
                    ptr = self
                        .builder
                        .build_load(
                            self.ptr_ty(),
                            ptr,
                            &format!("global{}_export_ptr", global_index),
                        )?
                        .into_pointer_value();
                }
                let ordering = match ordering {
                    Ordering::AcqRel => AtomicOrdering::AcquireRelease,
                    Ordering::SeqCst => AtomicOrdering::SequentiallyConsistent,
                };
                let res =
                    self.builder
                        .build_cmpxchg(ptr, expected, replacement, ordering, ordering)?;
                // struct is { loaded: i32, equal: i1 }
                let res = self
                    .builder
                    .build_extract_value(res, 0, "atomic.rmw.loaded")?
                    .into_int_value();
                match ty {
                    ValType::I32 => self.frame_push(FrameValue::I32(res)),
                    ValType::I64 => self.frame_push(FrameValue::I64(res)),
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }

    fn visit_table_atomic_get(
        &mut self,
        ordering: wasmparser::Ordering,
        table_index: u32,
    ) -> Self::Output {
        todo!()
    }

    fn visit_table_atomic_set(
        &mut self,
        ordering: wasmparser::Ordering,
        table_index: u32,
    ) -> Self::Output {
        todo!()
    }

    fn visit_table_atomic_rmw_xchg(
        &mut self,
        ordering: wasmparser::Ordering,
        table_index: u32,
    ) -> Self::Output {
        todo!()
    }

    fn visit_table_atomic_rmw_cmpxchg(
        &mut self,
        ordering: wasmparser::Ordering,
        table_index: u32,
    ) -> Self::Output {
        todo!()
    }

    // SIMD
    fn visit_v128_load(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 16, self.ctx.i64_type().vec_type(2), false)
    }

    fn visit_v128_load8x8_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 8, self.ctx.i8_type().vec_type(8), true)
    }

    fn visit_v128_load8x8_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 8, self.ctx.i8_type().vec_type(8), false)
    }

    fn visit_v128_load16x4_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 8, self.ctx.i16_type().vec_type(4), true)
    }

    fn visit_v128_load16x4_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 8, self.ctx.i16_type().vec_type(4), false)
    }

    fn visit_v128_load32x2_s(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 8, self.ctx.i32_type().vec_type(2), true)
    }

    fn visit_v128_load32x2_u(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load(&memarg, 8, self.ctx.i32_type().vec_type(2), false)
    }

    fn visit_v128_load8_splat(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load_splat(&memarg, 1, self.ctx.i8_type())
    }

    fn visit_v128_load16_splat(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load_splat(&memarg, 2, self.ctx.i16_type())
    }

    fn visit_v128_load32_splat(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load_splat(&memarg, 4, self.ctx.i32_type())
    }

    fn visit_v128_load64_splat(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_load_splat(&memarg, 8, self.ctx.i64_type())
    }

    fn visit_v128_load32_zero(&mut self, memarg: MemArg) -> Self::Output {
        let ptr = self.get_memory_ptr(&memarg, 4, "v128.load32.zero.ptr", false)?;
        let val = self
            .builder
            .build_load(self.ctx.i32_type(), ptr, "v128.load32.zero.load")?
            .into_int_value();
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        let alignment = if !self.vmctx.cgopt.enable_simd_strict_align {
            1u32
        } else {
            2u32.pow(memarg.align as u32)
        };
        inst.set_alignment(alignment).unwrap();
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let res = self.ctx.i32_type().vec_type(4).get_undef();
        let zeros = VectorType::const_vector(&[self.ctx.i32_type().const_zero(); 4]);
        let val = self.builder.build_insert_element(
            res,
            val,
            self.ctx.i32_type().const_zero(),
            "v128.load32.zero.insert",
        )?;
        let const_vec = vec![
            self.ctx.i32_type().const_int(0, false),
            self.ctx.i32_type().const_int(4, false),
            self.ctx.i32_type().const_int(4, false),
            self.ctx.i32_type().const_int(4, false),
        ];
        let mask = VectorType::const_vector(&const_vec);
        let val =
            self.builder
                .build_shuffle_vector(val, zeros, mask, "v128.load32.zero.shuffle")?;
        self.build_bitcast_and_push_v128(val, "v128.load32.zero.bitcast")
    }

    fn visit_v128_load64_zero(&mut self, memarg: MemArg) -> Self::Output {
        let ptr = self.get_memory_ptr(&memarg, 8, "v128.load64.zero.ptr", false)?;
        let val = self
            .builder
            .build_load(self.ctx.i64_type(), ptr, "v128.load64.zero.load")?
            .into_int_value();
        let inst = self
            .last_block()
            .get_last_instruction()
            .context("last inst")?;
        let alignment = if !self.vmctx.cgopt.enable_simd_strict_align {
            1u32
        } else {
            2u32.pow(memarg.align as u32)
        };
        inst.set_alignment(alignment).unwrap();
        if self.vmctx.cgopt.enable_volatile_load {
            inst.set_volatile(true).unwrap();
        }
        let res = self.ctx.i64_type().vec_type(2).get_undef();
        let zeros = VectorType::const_vector(&[self.ctx.i64_type().const_zero(); 2]);
        let val = self.builder.build_insert_element(
            res,
            val,
            self.ctx.i64_type().const_zero(),
            "v128.load64.zero.insert",
        )?;
        let const_vec = vec![
            self.ctx.i64_type().const_int(0, false),
            self.ctx.i64_type().const_int(2, false),
        ];
        let mask = VectorType::const_vector(&const_vec);
        let val =
            self.builder
                .build_shuffle_vector(val, zeros, mask, "v128.load64.zero.shuffle")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_store(&mut self, memarg: MemArg) -> Self::Output {
        self.build_v128_store(&memarg, 16)
    }

    fn visit_v128_load8_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_load_lane(&memarg, self.ctx.i8_type().vec_type(16), lane, 1)
    }

    fn visit_v128_load16_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_load_lane(&memarg, self.ctx.i16_type().vec_type(8), lane, 2)
    }

    fn visit_v128_load32_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_load_lane(&memarg, self.ctx.i32_type().vec_type(4), lane, 4)
    }

    fn visit_v128_load64_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_load_lane(&memarg, self.ctx.i64_type().vec_type(2), lane, 8)
    }

    fn visit_v128_store8_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_store_lane(&memarg, self.ctx.i8_type().vec_type(16), lane, 1)
    }

    fn visit_v128_store16_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_store_lane(&memarg, self.ctx.i16_type().vec_type(8), lane, 2)
    }

    fn visit_v128_store32_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_store_lane(&memarg, self.ctx.i32_type().vec_type(4), lane, 4)
    }

    fn visit_v128_store64_lane(&mut self, memarg: MemArg, lane: u8) -> Self::Output {
        self.build_v128_store_lane(&memarg, self.ctx.i64_type().vec_type(2), lane, 8)
    }

    fn visit_v128_const(&mut self, value: wasmparser::V128) -> Self::Output {
        let val = VectorType::const_vector(
            &value
                .bytes()
                .map(|elem| self.ctx.i8_type().const_int(elem as u64, false)),
        );
        self.build_bitcast_and_push_v128(val, "v128.const.bitcast")
    }

    fn visit_i8x16_shuffle(&mut self, lanes: [u8; 16]) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.shuffle.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.shuffle.val1")?;
        let mask = lanes
            .iter()
            .map(|num| self.ctx.i32_type().const_int(*num as u64, false))
            .collect::<Vec<IntValue>>();
        let mask = VectorType::const_vector(&mask);
        let val = self
            .builder
            .build_shuffle_vector(val1, val2, mask, "i8x16.shuffle.shuffle")?;
        self.build_bitcast_and_push_v128(val, "i8x16.shuffle.bitcast")
    }

    fn visit_i8x16_extract_lane_s(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val = self.build_pop_v128_and_bitcast(ty, "i8x16.extract_lanes.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "i8x16.extract_lanes.extract",
            )?
            .into_int_value();
        let val = self.builder.build_int_s_extend(
            val,
            self.ctx.i32_type(),
            "i8x16.extract_lanes.sext",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i8x16_extract_lane_u(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val = self.build_pop_v128_and_bitcast(ty, "i8x16.extract_laneu.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "i8x16.extract_laneu.extract",
            )?
            .into_int_value();
        let val = self.builder.build_int_z_extend(
            val,
            self.ctx.i32_type(),
            "i8x16.extract_laneu.zext",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i8x16_replace_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val = self
            .frame_pop()
            .context("i8x16.replace_lane.val")?
            .get_i32()?;
        let vector = self.build_pop_v128_and_bitcast(ty, "i8x16.replace_lane.vector")?;
        let val =
            self.builder
                .build_int_truncate(val, self.ctx.i8_type(), "i8x16.replace_lane.trunc")?;
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(lane as u64, false),
            "i8x16.replace_lane.insert",
        )?;
        self.build_bitcast_and_push_v128(vector, "i8x16.replace_lane.bitcast")
    }

    fn visit_i16x8_extract_lane_s(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val = self.build_pop_v128_and_bitcast(ty, "i16x8.extract_lanes.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "i16x8.extract_lanes.extract",
            )?
            .into_int_value();
        let val = self.builder.build_int_s_extend(
            val,
            self.ctx.i32_type(),
            "i16x8.extract_lanes.sext",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i16x8_extract_lane_u(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val = self.build_pop_v128_and_bitcast(ty, "i16x8.extract_laneu.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "i16x8.extract_laneu.extract",
            )?
            .into_int_value();
        let val = self.builder.build_int_z_extend(
            val,
            self.ctx.i32_type(),
            "i16x8.extract_laneu.zext",
        )?;
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i16x8_replace_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val = self
            .frame_pop()
            .context("i16x8.replace_lane.val")?
            .get_i32()?;
        let vector = self.build_pop_v128_and_bitcast(ty, "i16x8.replace_lane.vector")?;
        let val = self.builder.build_int_truncate(
            val,
            self.ctx.i16_type(),
            "i16x8.replace_lane.trunc",
        )?;
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(lane as u64, false),
            "i16x8.replace_lane.insert",
        )?;
        self.build_bitcast_and_push_v128(vector, "i16x8.replace_lane.bitcast")
    }

    fn visit_i32x4_extract_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "i32x4.extract_lane.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "i32x4.extract_lane.extract",
            )?
            .into_int_value();
        self.frame_push(FrameValue::I32(val));
        Ok(())
    }

    fn visit_i32x4_replace_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val = self
            .frame_pop()
            .context("i32x4.replace_lane.val")?
            .get_i32()?;
        let vector = self.build_pop_v128_and_bitcast(ty, "i32x4.replace_lane.vector")?;
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(lane as u64, false),
            "i32x4.replace_lane.insert",
        )?;
        self.build_bitcast_and_push_v128(vector, "i32x4.replace_lane.bitcast")
    }

    fn visit_i64x2_extract_lane(&mut self, lane: u8) -> Self::Output {
        let val = self
            .frame_pop()
            .context("i64x2.extract_lane.val")?
            .get_v128()?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "i64x2.extract_lane.extract",
            )?
            .into_int_value();
        self.frame_push(FrameValue::I64(val));
        Ok(())
    }

    fn visit_i64x2_replace_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.i64_type().vec_type(2);
        let val = self
            .frame_pop()
            .context("i64x2.replace_lane.val")?
            .get_i64()?;
        let vector = self.build_pop_v128_and_bitcast(ty, "i64x2.replace_lane.vector")?;
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(lane as u64, false),
            "i64x2.replace_lane.insert",
        )?;
        self.build_bitcast_and_push_v128(vector, "i64x2.replace_lane.bitcast")
    }

    fn visit_f32x4_extract_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "f32x4.extract_lane.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "f32x4.extract_lane.extract",
            )?
            .into_float_value();
        self.frame_push(FrameValue::F32(val));
        Ok(())
    }

    fn visit_f32x4_replace_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self
            .frame_pop()
            .context("f32x4.replace_lane.val")?
            .get_f32()?;
        let vector = self.build_pop_v128_and_bitcast(ty, "f32x4.replace_lane.vector")?;
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(lane as u64, false),
            "f32x4.replace_lane.insert",
        )?;
        self.build_bitcast_and_push_v128(vector, "f32x4.replace_lane.bitcast")
    }

    fn visit_f64x2_extract_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "f64x2.extract_lane.val")?;
        let val = self
            .builder
            .build_extract_element(
                val,
                self.ctx.i32_type().const_int(lane as u64, false),
                "f64x2.extract_lane.extract",
            )?
            .into_float_value();
        self.frame_push(FrameValue::F64(val));
        Ok(())
    }

    fn visit_f64x2_replace_lane(&mut self, lane: u8) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self
            .frame_pop()
            .context("f64x2.replace_lane.val")?
            .get_f64()?;
        let vector = self.build_pop_v128_and_bitcast(ty, "f64x2.replace_lane.vector")?;
        let vector = self.builder.build_insert_element(
            vector,
            val,
            self.ctx.i32_type().const_int(lane as u64, false),
            "f64x2.replace_lane.insert",
        )?;
        self.build_bitcast_and_push_v128(vector, "f64x2.replace_lane.bitcast")
    }

    fn visit_i8x16_swizzle(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let mask = self.build_pop_v128_and_bitcast(ty, "i8x16.swizzle.mask")?;
        let val = self.build_pop_v128_and_bitcast(ty, "i8x16.swizzle.val")?;
        if self.vmctx.cgopt.is_arm32() || self.vmctx.cgopt.is_aarch64() {
            let name = if self.vmctx.cgopt.is_aarch64() {
                "llvm.aarch64.neon.tbl1"
            } else {
                "llvm.arm.neon.vtbl1"
            };
            let tbl1 = Intrinsic::find(name).context("arm tbl1")?;
            let tbl1 = tbl1
                .get_declaration(&self.module, &[ty.into()])
                .context("arm tbl1")?;
            let res = self
                .builder
                .build_call(tbl1, &[val.into(), mask.into()], "call intrinsic")?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value();
            return self.build_bitcast_and_push_v128(res, "i8x16.swizzle.bitcast");
        }
        let const_vec = VectorType::const_vector(&[self.ctx.i8_type().const_int(16u64, false); 16]);
        let cond = self.builder.build_int_compare(
            IntPredicate::UGE,
            mask,
            const_vec,
            "i8x16.swizzle.icmp",
        )?;
        let res = if self.vmctx.cgopt.is_x86() && self.vmctx.cgopt.has_feature("ssse3") {
            let lane =
                VectorType::const_vector(&[self.ctx.i8_type().const_int(0x80u64, false); 16]);
            let mask = self
                .builder
                .build_select(cond, lane, mask, "i8x16.swizzle.select_mask")?
                .into_vector_value();
            let pshufb = Intrinsic::find("llvm.x86.ssse3.pshuf.b.128").context("pshufb")?;
            let pshufb = pshufb
                .get_declaration(&self.module, &[])
                .context("pshufb")?;
            self.builder
                .build_call(
                    pshufb,
                    &[val.into(), mask.into()],
                    "i8x16.swizzle.call_intrinsic",
                )?
                .try_as_basic_value()
                .expect_left("non void func")
                .into_vector_value()
        } else {
            let zeros = VectorType::const_vector(&[self.ctx.i8_type().const_zero(); 16]);
            let mask = self
                .builder
                .build_select(cond, zeros, mask, "i8x16.swizzle.select_mask")?
                .into_vector_value();
            let mut res = self.ctx.i8_type().vec_type(16).get_undef();
            for i in 0..16 {
                let now = self.ctx.i32_type().const_int(i as u64, false);
                let index = self
                    .builder
                    .build_extract_element(mask, now, "i8x16.swizzle.extract_index")?
                    .into_int_value();
                let condition = self
                    .builder
                    .build_extract_element(cond, now, "i8x16.swizzle.extract_cond")?
                    .into_int_value();
                let value = self
                    .builder
                    .build_extract_element(val, index, "i8x16.swizzle.extract_val")?
                    .into_int_value();
                let value = self
                    .builder
                    .build_select(
                        condition,
                        self.ctx.i8_type().const_zero(),
                        value,
                        "i8x16.swizzle.select",
                    )?
                    .into_int_value();
                res = self
                    .builder
                    .build_insert_element(res, value, now, "i8x16.swizzle.insert")?;
            }
            res
        };
        self.build_bitcast_and_push_v128(res, "i8x16.swizzle.bitcast")
    }

    fn visit_i8x16_splat(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i8x16.splat.val")?.get_i32()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i8_type(), "i8x16.splat.trunc")?;
        let val = self.build_v128_splat(val.into(), self.ctx.i8_type().vec_type(16))?;
        self.build_bitcast_and_push_v128(val, "i8x16.splat.bitcast")
    }

    fn visit_i16x8_splat(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i16x8.splat.val")?.get_i32()?;
        let val = self
            .builder
            .build_int_truncate(val, self.ctx.i16_type(), "i16x8.splat.trunc")?;
        let val = self.build_v128_splat(val.into(), self.ctx.i16_type().vec_type(8))?;
        self.build_bitcast_and_push_v128(val, "i16x8.splat.bitcast")
    }

    fn visit_i32x4_splat(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i32x4.splat.val")?.get_i32()?;
        let val = self.build_v128_splat(val.into(), self.ctx.i32_type().vec_type(4))?;
        self.build_bitcast_and_push_v128(val, "i32x4.splat.bitcast")
    }

    fn visit_i64x2_splat(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64x2.splat.val")?.get_i64()?;
        let val = self.build_v128_splat(val.into(), self.ctx.i64_type().vec_type(2))?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_f32x4_splat(&mut self) -> Self::Output {
        let val = self.frame_pop().context("f32x4.splat.val")?.get_f32()?;
        let val = self.build_v128_splat(val.into(), self.ctx.f32_type().vec_type(4))?;
        self.build_bitcast_and_push_v128(val, "f32x4.splat.bitcast")
    }

    fn visit_f64x2_splat(&mut self) -> Self::Output {
        let val = self.frame_pop().context("f64x2.splat.val")?.get_f64()?;
        let val = self.build_v128_splat(val.into(), self.ctx.f64_type().vec_type(2))?;
        self.build_bitcast_and_push_v128(val, "f64x2.splat.bitcast")
    }

    fn visit_i8x16_eq(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.eq",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::EQ,
        )
    }

    fn visit_i8x16_ne(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.ne",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::NE,
        )
    }

    fn visit_i8x16_lt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.lt_s",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::SLT,
        )
    }

    fn visit_i8x16_lt_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.lt_u",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::ULT,
        )
    }

    fn visit_i8x16_gt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.gt_s",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::SGT,
        )
    }

    fn visit_i8x16_gt_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.gt_u",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::UGT,
        )
    }

    fn visit_i8x16_le_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.le_s",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::SLE,
        )
    }

    fn visit_i8x16_le_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.le_u",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::ULE,
        )
    }

    fn visit_i8x16_ge_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.ge_s",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::SGE,
        )
    }

    fn visit_i8x16_ge_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i8x16.ge_u",
            self.ctx.i8_type().vec_type(16),
            IntPredicate::UGE,
        )
    }

    fn visit_i16x8_eq(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.eq",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::EQ,
        )
    }

    fn visit_i16x8_ne(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.ne",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::NE,
        )
    }

    fn visit_i16x8_lt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.lt_s",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::SLT,
        )
    }

    fn visit_i16x8_lt_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.lt_u",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::ULT,
        )
    }

    fn visit_i16x8_gt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.gt_s",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::SGT,
        )
    }

    fn visit_i16x8_gt_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.gt_u",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::UGT,
        )
    }

    fn visit_i16x8_le_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.le_s",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::SLE,
        )
    }

    fn visit_i16x8_le_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.le_u",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::ULE,
        )
    }

    fn visit_i16x8_ge_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.ge_s",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::SGE,
        )
    }

    fn visit_i16x8_ge_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i16x8.ge_u",
            self.ctx.i16_type().vec_type(8),
            IntPredicate::UGE,
        )
    }

    fn visit_i32x4_eq(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::EQ,
        )
    }

    fn visit_i32x4_ne(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::NE,
        )
    }

    fn visit_i32x4_lt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::SLT,
        )
    }

    fn visit_i32x4_lt_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::ULT,
        )
    }

    fn visit_i32x4_gt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::SGT,
        )
    }

    fn visit_i32x4_gt_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::UGT,
        )
    }

    fn visit_i32x4_le_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::SLE,
        )
    }

    fn visit_i32x4_le_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::ULE,
        )
    }

    fn visit_i32x4_ge_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::SGE,
        )
    }

    fn visit_i32x4_ge_u(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i32x4.eq",
            self.ctx.i32_type().vec_type(4),
            IntPredicate::UGE,
        )
    }

    fn visit_i64x2_eq(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i64x2.eq",
            self.ctx.i64_type().vec_type(2),
            IntPredicate::EQ,
        )
    }

    fn visit_i64x2_ne(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i64x2.ne",
            self.ctx.i64_type().vec_type(2),
            IntPredicate::NE,
        )
    }

    fn visit_i64x2_lt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i64x2.lt_s",
            self.ctx.i64_type().vec_type(2),
            IntPredicate::SLT,
        )
    }

    fn visit_i64x2_gt_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i64x2.gt_s",
            self.ctx.i64_type().vec_type(2),
            IntPredicate::SGT,
        )
    }

    fn visit_i64x2_le_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i64x2.le_s",
            self.ctx.i64_type().vec_type(2),
            IntPredicate::SLE,
        )
    }

    fn visit_i64x2_ge_s(&mut self) -> Self::Output {
        self.build_v128_int_binop(
            "i64x2.ge_s",
            self.ctx.i64_type().vec_type(2),
            IntPredicate::SGE,
        )
    }

    fn visit_f32x4_eq(&mut self) -> Self::Output {
        // Returns true if `left` == `right` and neither are NaN
        self.build_f32x4_binop("f32x4.eq", FloatPredicate::OEQ)
    }

    fn visit_f32x4_ne(&mut self) -> Self::Output {
        // Returns true if `left` != `right` and either are NaN
        self.build_f32x4_binop("f32x4.ne", FloatPredicate::UNE)
    }

    fn visit_f32x4_lt(&mut self) -> Self::Output {
        self.build_f32x4_binop("f32x4.lt", FloatPredicate::OLT)
    }

    fn visit_f32x4_gt(&mut self) -> Self::Output {
        self.build_f32x4_binop("f32x4.gt", FloatPredicate::OGT)
    }

    fn visit_f32x4_le(&mut self) -> Self::Output {
        self.build_f32x4_binop("f32x4.le", FloatPredicate::OLE)
    }

    fn visit_f32x4_ge(&mut self) -> Self::Output {
        self.build_f32x4_binop("f32x4.ge", FloatPredicate::OGE)
    }

    fn visit_f64x2_eq(&mut self) -> Self::Output {
        // Returns true if `left` == `right` and neither are NaN
        self.build_f64x2_binop("f64x2.eq", FloatPredicate::OEQ)
    }

    fn visit_f64x2_ne(&mut self) -> Self::Output {
        // Returns true if `left` != `right` and either are NaN
        self.build_f64x2_binop("f64x2.ne", FloatPredicate::UNE)
    }

    fn visit_f64x2_lt(&mut self) -> Self::Output {
        self.build_f64x2_binop("f64x2.lt", FloatPredicate::OLT)
    }

    fn visit_f64x2_gt(&mut self) -> Self::Output {
        self.build_f64x2_binop("f64x2.gt", FloatPredicate::OGT)
    }

    fn visit_f64x2_le(&mut self) -> Self::Output {
        self.build_f64x2_binop("f64x2.le", FloatPredicate::OLE)
    }

    fn visit_f64x2_ge(&mut self) -> Self::Output {
        self.build_f64x2_binop("f64x2.ge", FloatPredicate::OGE)
    }

    fn visit_v128_not(&mut self) -> Self::Output {
        let val = self.frame_pop().context("v128.not.val")?.get_v128()?;
        let val = self.builder.build_not(val, "v128.not")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_and(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("v128.and.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("v128.and.val1")?.get_v128()?;
        let val = self.builder.build_and(val1, val2, "v128.and")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_andnot(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("v128.andnot.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("v128.andnot.val1")?.get_v128()?;
        let val2 = self.builder.build_not(val2, "v128.andnot.not")?;
        let val = self.builder.build_and(val1, val2, "v128.andnot.and")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_or(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("v128.or.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("v128.or.val1")?.get_v128()?;
        let val = self.builder.build_or(val1, val2, "v128.or")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_xor(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("v128.xor.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("v128.xor.val1")?.get_v128()?;
        let val = self.builder.build_xor(val1, val2, "v128.xor")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_bitselect(&mut self) -> Self::Output {
        let val3 = self
            .frame_pop()
            .context("v128.bitselect.val3")?
            .get_v128()?;
        let val2 = self
            .frame_pop()
            .context("v128.bitselect.val2")?
            .get_v128()?;
        let val1 = self
            .frame_pop()
            .context("v128.bitselect.val1")?
            .get_v128()?;
        let val1 = self.builder.build_and(val1, val3, "v128.bitselect.and")?;
        let val3 = self.builder.build_not(val3, "v128.bitselect.not")?;
        let val2 = self.builder.build_and(val2, val3, "v128.bitselect.and")?;
        let val = self.builder.build_or(val1, val2, "v128.bitselect")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_v128_any_true(&mut self) -> Self::Output {
        let vec_ty = self.ctx.bool_type().vec_type(128);
        let val = self.build_pop_v128_and_bitcast(vec_ty, "v128.any_true.val")?;
        let bitwise_or =
            Intrinsic::find("llvm.vector.reduce.or").context("llvm.vector.reduce.or")?;
        let bitwise_or = bitwise_or
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.vector.reduce.or.v128i1")?;
        let res =
            self.builder
                .build_call(bitwise_or, &[val.into()], "v128.any_true.call_intrinsic")?;
        let res = res
            .try_as_basic_value()
            .expect_left("non void func")
            .into_int_value();
        let res =
            self.builder
                .build_int_z_extend(res, self.ctx.i32_type(), "v128.any_true.int_zext")?;
        self.frame_push(FrameValue::I32(res));
        Ok(())
    }

    fn visit_i8x16_abs(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i8_type().vec_type(16);
        let val = self.build_pop_v128_and_bitcast(vec_ty, "i8x16.abs.val")?;
        let abs = Intrinsic::find("llvm.abs").context("llvm.abs")?;
        let abs = abs
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.abs.i8x16")?;
        let is_int_min_posion = self.ctx.bool_type().const_zero();
        let val =
            self.builder
                .build_call(abs, &[val.into(), is_int_min_posion.into()], "i8x16.abs")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.abs.bitcast")
    }

    fn visit_i8x16_neg(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i8_type().vec_type(16), "i8x16.neg.val")?;
        let val = self.builder.build_int_neg(val, "i8x16.neg")?;
        self.build_bitcast_and_push_v128(val, "i8x16.neg.bitcast")
    }

    fn visit_i8x16_popcnt(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val = self.build_pop_v128_and_bitcast(ty, "i8x16.popcnt.val")?;
        let ctpop = Intrinsic::find("llvm.ctpop").context("llvm.ctpop")?;
        let ctpop = ctpop
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.ctpop.i8x16")?;
        let val = self
            .builder
            .build_call(ctpop, &[val.into()], "i8x16.popcnt")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.popcnt.bitcast")
    }

    fn visit_i8x16_all_true(&mut self) -> Self::Output {
        self.build_v128_all_true(self.ctx.i8_type().vec_type(16))
    }

    fn visit_i8x16_bitmask(&mut self) -> Self::Output {
        self.build_v128_bitmask(self.ctx.i8_type().vec_type(16))
    }

    fn visit_i8x16_narrow_i16x8_s(&mut self) -> Self::Output {
        let min = (!0u16) & (!i8::MAX as u16);
        let max = i8::MAX;
        self.build_v128_narrow(
            self.ctx.i16_type(),
            self.ctx.i8_type(),
            min as u64,
            max as u64,
            128,
            true,
        )
    }

    fn visit_i8x16_narrow_i16x8_u(&mut self) -> Self::Output {
        let min = 0;
        let max = u8::MAX;
        self.build_v128_narrow(
            self.ctx.i16_type(),
            self.ctx.i8_type(),
            min as u64,
            max as u64,
            128,
            false,
        )
    }

    fn visit_i8x16_shl(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i8_type().vec_type(16), true, false)
    }

    fn visit_i8x16_shr_s(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i8_type().vec_type(16), false, true)
    }

    fn visit_i8x16_shr_u(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i8_type().vec_type(16), false, false)
    }

    fn visit_i8x16_add(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.add.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.add.val1")?;
        let val = self.builder.build_int_add(val1, val2, "i8x16.add")?;
        self.build_bitcast_and_push_v128(val, "i8x16.add.bitcast")
    }

    fn visit_i8x16_add_sat_s(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.add.sats.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.add.sats.val1")?;
        let sadd = Intrinsic::find("llvm.sadd.sat").context("llvm.sadd.sat")?;
        let sadd = sadd
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.sadd.sat.i8x16")?;
        let val = self
            .builder
            .build_call(sadd, &[val1.into(), val2.into()], "i8x16.add.sats")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.add.sats.bitcast")
    }

    fn visit_i8x16_add_sat_u(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.add.satu.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.add.satu.val1")?;
        let uadd = Intrinsic::find("llvm.uadd.sat").context("llvm.uadd.sat")?;
        let uadd = uadd
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.uadd.sat.i8x16")?;
        let val = self
            .builder
            .build_call(uadd, &[val1.into(), val2.into()], "i8x16.add.satu")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.add.satu.bitcast")
    }

    fn visit_i8x16_sub(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.sub.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.sub.val1")?;
        let val = self.builder.build_int_sub(val1, val2, "i8x16.sub")?;
        self.build_bitcast_and_push_v128(val, "i8x16.sub.bitcast")
    }

    fn visit_i8x16_sub_sat_s(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.sub.sats.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.sub.sats.val1")?;
        let ssub = Intrinsic::find("llvm.ssub.sat").context("llvm.ssub.sat")?;
        let ssub = ssub
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.ssub.sat.i8x16")?;
        let val = self
            .builder
            .build_call(ssub, &[val1.into(), val2.into()], "i8x16.sub.sats")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.sub.sats.bitcast")
    }

    fn visit_i8x16_sub_sat_u(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.sub.satu.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.sub.satu.val1")?;
        let ssub = Intrinsic::find("llvm.usub.sat").context("llvm.usub.sat")?;
        let ssub = ssub
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.ssub.sat.i8x16")?;
        let val = self
            .builder
            .build_call(ssub, &[val1.into(), val2.into()], "i8x16.sub.sats")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.sub.sats.bitcast")
    }

    fn visit_i8x16_min_s(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.min_s.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.min_s.val1")?;
        let smin = Intrinsic::find("llvm.smin").context("llvm.smin")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.smin.i8x16")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i8x16.min_s")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.min_s.bitcast")
    }

    fn visit_i8x16_min_u(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.min_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.min_u.val1")?;
        let umin = Intrinsic::find("llvm.umin").context("llvm.umin")?;
        let umin = umin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.umin.i8x16")?;
        let val = self
            .builder
            .build_call(umin, &[val1.into(), val2.into()], "i8x16.min_u")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.min_u.bitcast")
    }

    fn visit_i8x16_max_s(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.max_s.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.max_s.val1")?;
        let smax = Intrinsic::find("llvm.smax").context("llvm.smax")?;
        let smax = smax
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.smax.i8x16")?;
        let val = self
            .builder
            .build_call(smax, &[val1.into(), val2.into()], "i8x16.max_s")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.max_s.bitcast")
    }

    fn visit_i8x16_max_u(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.max_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.max_u.val1")?;
        let umax = Intrinsic::find("llvm.umax").context("llvm.umax")?;
        let umax = umax
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.umax.i8x16")?;
        let val = self
            .builder
            .build_call(umax, &[val1.into(), val2.into()], "i8x16.max_u")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i8x16.max_u.bitcast")
    }

    fn visit_i8x16_avgr_u(&mut self) -> Self::Output {
        let ty = self.ctx.i8_type().vec_type(16);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i8x16.avgr_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i8x16.avgr_u.val1")?;
        let ones = VectorType::const_vector(&[self.ctx.i8_type().const_int(1u64, false); 16]);
        let val3 = self.builder.build_or(val1, val2, "i8x16.avgr_u.or")?;
        let val3 = self.builder.build_and(val3, ones, "i8x16.avgr_u.and")?;
        let val2 = self
            .builder
            .build_right_shift(val2, ones, false, "i8x16.avgr_u.lshr")?;
        let val1 = self
            .builder
            .build_right_shift(val1, ones, false, "i8x16.avgr_u.lshr")?;
        let val = self.builder.build_int_add(val1, val2, "i8x16.avgr_u.add")?;
        let val = self.builder.build_int_add(val, val3, "i8x16.avgr_u.add")?;
        self.build_bitcast_and_push_v128(val, "i8x16.avgr_u.bitcast")
    }

    fn visit_i16x8_extadd_pairwise_i8x16_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i8_type().vec_type(16), "i16x8.extadds")?;
        let mut odd_mask = vec![];
        let mut even_mask = vec![];
        for i in 0..16 {
            if i % 2 == 0 {
                even_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            } else {
                odd_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            }
        }
        let odd_mask = VectorType::const_vector(&odd_mask);
        let even_mask = VectorType::const_vector(&even_mask);
        let val1 = self
            .builder
            .build_shuffle_vector(val, val, even_mask, "i16x8.extadds.val1")?;
        let val2 = self
            .builder
            .build_shuffle_vector(val, val, odd_mask, "i16x8.extadds.val2")?;
        let val1 = self
            .builder
            .build_int_s_extend(val1, ty, "i16x8.extadds.val1.bitcast")?;
        let val2 = self
            .builder
            .build_int_s_extend(val2, ty, "i16x8.extadds.val2.bitcast")?;
        let val = self.builder.build_int_add(val1, val2, "i16x8.extadds")?;
        self.build_bitcast_and_push_v128(val, "i16x8.extadds.bitcast")
    }

    fn visit_i16x8_extadd_pairwise_i8x16_u(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i8_type().vec_type(16), "i16x8.extadds")?;
        let mut odd_mask = vec![];
        let mut even_mask = vec![];
        for i in 0..16 {
            if i % 2 == 0 {
                even_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            } else {
                odd_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            }
        }
        let odd_mask = VectorType::const_vector(&odd_mask);
        let even_mask = VectorType::const_vector(&even_mask);
        let val1 = self
            .builder
            .build_shuffle_vector(val, val, even_mask, "i16x8.extadds.val1")?;
        let val2 = self
            .builder
            .build_shuffle_vector(val, val, odd_mask, "i16x8.extadds.val2")?;
        let val1 = self
            .builder
            .build_int_z_extend(val1, ty, "i16x8.extadds.val1.bitcast")?;
        let val2 = self
            .builder
            .build_int_z_extend(val2, ty, "i16x8.extadds.val2.bitcast")?;
        let val = self.builder.build_int_add(val1, val2, "i16x8.extadds")?;
        self.build_bitcast_and_push_v128(val, "i16x8.extadds.bitcast")
    }

    fn visit_i16x8_abs(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i16_type().vec_type(8);
        let val = self.build_pop_v128_and_bitcast(vec_ty, "i16x8.abs.val")?;
        let abs = Intrinsic::find("llvm.abs").context("llvm.abs")?;
        let abs = abs
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.abs.i16x8")?;
        let is_int_min_posion = self.ctx.bool_type().const_zero();
        let val =
            self.builder
                .build_call(abs, &[val.into(), is_int_min_posion.into()], "i16x8.abs")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.abs.bitcast")
    }

    fn visit_i16x8_neg(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i16_type().vec_type(8), "i16x8.neg.val")?;
        let val = self.builder.build_int_neg(val, "i16x8.neg")?;
        self.build_bitcast_and_push_v128(val, "i16x8.neg.bitcast")
    }

    fn visit_i16x8_q15mulr_sat_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let ty2 = self.ctx.i32_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.q15mulr.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.q15mulr.val1")?;
        let val2 = self
            .builder
            .build_int_s_extend(val2, ty2, "i16x8.q15mulr.val2.sext")?;
        let val1 = self
            .builder
            .build_int_s_extend(val1, ty2, "i16x8.q15mulr.val1.sext")?;
        let const_vec =
            VectorType::const_vector(&[self.ctx.i32_type().const_int(0x4000 as u64, false); 8]);
        let offset =
            VectorType::const_vector(&[self.ctx.i32_type().const_int(15 as u64, false); 8]);
        let val = self
            .builder
            .build_int_mul(val1, val2, "i16x8.q15mulr.mul")?;
        let val = self
            .builder
            .build_int_add(val, const_vec, "i16x8.q15mulr.add")?;
        let val = self
            .builder
            .build_right_shift(val, offset, true, "i16x8.q15mulr.ashr")?;

        let min = (!0u32) & (!i16::MAX as u32);
        let max = i16::MAX;
        let const_vec = vec![self.ctx.i32_type().const_int(min as u64, true); 8];
        let const_vec = VectorType::const_vector(&const_vec);
        let smax_func = Intrinsic::find("llvm.smax").context("llvm.smax")?;
        let smax_func = smax_func
            .get_declaration(&self.module, &[ty2.into()])
            .context("llvm.smax")?;
        let val = self
            .builder
            .build_call(
                smax_func,
                &[val.into(), const_vec.into()],
                "i16x8.q15mulr.call_smax",
            )?
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();

        let const_vec = vec![self.ctx.i32_type().const_int(max as u64, true); 8];
        let const_vec = VectorType::const_vector(&const_vec);
        let smin_func = Intrinsic::find("llvm.smin").context("llvm.smin")?;
        let smin_func = smin_func
            .get_declaration(&self.module, &[ty2.into()])
            .context("llvm.smin")?;
        let val = self
            .builder
            .build_call(
                smin_func,
                &[val.into(), const_vec.into()],
                "i16x8.q15mulr.call_smin",
            )?
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let val = self
            .builder
            .build_int_truncate(val, ty, "i16x8.q15mulr.trunc")?;
        self.build_bitcast_and_push_v128(val, "i16x8.q15mulr.bitcast")
    }

    fn visit_i16x8_all_true(&mut self) -> Self::Output {
        self.build_v128_all_true(self.ctx.i16_type().vec_type(8))
    }

    fn visit_i16x8_bitmask(&mut self) -> Self::Output {
        self.build_v128_bitmask(self.ctx.i16_type().vec_type(8))
    }

    fn visit_i16x8_narrow_i32x4_s(&mut self) -> Self::Output {
        let min = (!0u32) & (!i16::MAX as u32);
        let max = i16::MAX;
        self.build_v128_narrow(
            self.ctx.i32_type(),
            self.ctx.i16_type(),
            min as u64,
            max as u64,
            128,
            true,
        )
    }

    fn visit_i16x8_narrow_i32x4_u(&mut self) -> Self::Output {
        let min = 0;
        let max = u16::MAX;
        self.build_v128_narrow(
            self.ctx.i32_type(),
            self.ctx.i16_type(),
            min as u64,
            max as u64,
            128,
            false,
        )
    }

    fn visit_i16x8_extend_low_i8x16_s(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i8_type(), self.ctx.i16_type(), 128, true, true)
    }

    fn visit_i16x8_extend_high_i8x16_s(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i8_type(), self.ctx.i16_type(), 128, false, true)
    }

    fn visit_i16x8_extend_low_i8x16_u(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i8_type(), self.ctx.i16_type(), 128, true, false)
    }

    fn visit_i16x8_extend_high_i8x16_u(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i8_type(), self.ctx.i16_type(), 128, false, false)
    }

    fn visit_i16x8_shl(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i16_type().vec_type(8), true, false)
    }

    fn visit_i16x8_shr_s(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i16_type().vec_type(8), false, true)
    }

    fn visit_i16x8_shr_u(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i16_type().vec_type(8), false, false)
    }

    fn visit_i16x8_add(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.add.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.add.val1")?;
        let val = self.builder.build_int_add(val1, val2, "i16x8.add")?;
        self.build_bitcast_and_push_v128(val, "i16x8.add.bitcast")
    }

    fn visit_i16x8_add_sat_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.add.sats.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.add.sats.val1")?;
        let sadd = Intrinsic::find("llvm.sadd.sat").context("llvm.sadd.sat")?;
        let sadd = sadd
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.sadd.sat.i16x8")?;
        let val = self
            .builder
            .build_call(sadd, &[val1.into(), val2.into()], "i16x8.add.sats")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.add.sats.bitcast")
    }

    fn visit_i16x8_add_sat_u(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.add.satu.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.add.satu.val1")?;
        let sadd = Intrinsic::find("llvm.uadd.sat").context("llvm.uadd.sat")?;
        let sadd = sadd
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.uadd.sat.i16x8")?;
        let val = self
            .builder
            .build_call(sadd, &[val1.into(), val2.into()], "i16x8.add.satu")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.add.satu.bitcast")
    }

    fn visit_i16x8_sub(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.sub.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.sub.val1")?;
        let val = self.builder.build_int_sub(val1, val2, "i16x8.sub")?;
        self.build_bitcast_and_push_v128(val, "i16x8.sub.bitcast")
    }

    fn visit_i16x8_sub_sat_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.sub.sats.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.sub.sats.val1")?;
        let sadd = Intrinsic::find("llvm.ssub.sat").context("llvm.ssub.sat")?;
        let sadd = sadd
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.ssub.sat.i16x8")?;
        let val = self
            .builder
            .build_call(sadd, &[val1.into(), val2.into()], "i16x8.sub.sats")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.sub.sats.bitcast")
    }

    fn visit_i16x8_sub_sat_u(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.sub.satu.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.sub.satu.val1")?;
        let sadd = Intrinsic::find("llvm.usub.sat").context("llvm.usub.sat")?;
        let sadd = sadd
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.usub.sat.i16x8")?;
        let val = self
            .builder
            .build_call(sadd, &[val1.into(), val2.into()], "i16x8.sub.satu")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.sub.satu.bitcast")
    }

    fn visit_i16x8_mul(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.mul.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.mul.val1")?;
        let val = self.builder.build_int_mul(val1, val2, "i16x8.mul")?;
        self.build_bitcast_and_push_v128(val, "i16x8.mul.bitcast")
    }

    fn visit_i16x8_min_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.min_s.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.min_s.val1")?;
        let smin = Intrinsic::find("llvm.smin").context("llvm.smin")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.smin.i16x8")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i16x8.min_s")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.min_s.bitcast")
    }

    fn visit_i16x8_min_u(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.min_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.min_u.val1")?;
        let smin = Intrinsic::find("llvm.umin").context("llvm.umin")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.umin.i16x8")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i16x8.min_u")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.min_u.bitcast")
    }

    fn visit_i16x8_max_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.max_s.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.max_s.val1")?;
        let smin = Intrinsic::find("llvm.smax").context("llvm.smax")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.smax.i16x8")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i16x8.max_s")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.max_s.bitcast")
    }

    fn visit_i16x8_max_u(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.max_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.max_u.val1")?;
        let smin = Intrinsic::find("llvm.umax").context("llvm.umax")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.umax.i16x8")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i16x8.max_u")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i16x8.max_u.bitcast")
    }

    fn visit_i16x8_avgr_u(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i16x8.avgr_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i16x8.avgr_u.val1")?;
        let ones = VectorType::const_vector(&[self.ctx.i16_type().const_int(1u64, false); 8]);
        let val3 = self.builder.build_or(val1, val2, "i16x8.avgr_u.or")?;
        let val3 = self.builder.build_and(val3, ones, "i16x8.avgr_u.and")?;
        let val2 = self
            .builder
            .build_right_shift(val2, ones, false, "i16x8.avgr_u.lshr")?;
        let val1 = self
            .builder
            .build_right_shift(val1, ones, false, "i16x8.avgr_u.lshr")?;
        let val = self.builder.build_int_add(val1, val2, "i16x8.avgr_u.add")?;
        let val = self.builder.build_int_add(val, val3, "i16x8.avgr_u.add")?;
        self.build_bitcast_and_push_v128(val, "i16x8.avgr_u.bitcast")
    }

    fn visit_i16x8_extmul_low_i8x16_s(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i8_type(), self.ctx.i16_type(), 128, true, true)
    }

    fn visit_i16x8_extmul_high_i8x16_s(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i8_type(), self.ctx.i16_type(), 128, false, true)
    }

    fn visit_i16x8_extmul_low_i8x16_u(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i8_type(), self.ctx.i16_type(), 128, true, false)
    }

    fn visit_i16x8_extmul_high_i8x16_u(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i8_type(), self.ctx.i16_type(), 128, false, false)
    }

    fn visit_i32x4_extadd_pairwise_i16x8_s(&mut self) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i16_type().vec_type(8), "i32x4.extadds")?;
        let mut odd_mask = vec![];
        let mut even_mask = vec![];
        for i in 0..8 {
            if i % 2 == 0 {
                even_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            } else {
                odd_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            }
        }
        let odd_mask = VectorType::const_vector(&odd_mask);
        let even_mask = VectorType::const_vector(&even_mask);
        let val1 = self
            .builder
            .build_shuffle_vector(val, val, even_mask, "i32x4.extadds.val1")?;
        let val2 = self
            .builder
            .build_shuffle_vector(val, val, odd_mask, "i32x4.extadds.val2")?;
        let val1 = self
            .builder
            .build_int_s_extend(val1, ty, "i32x4.extadds.val1.bitcast")?;
        let val2 = self
            .builder
            .build_int_s_extend(val2, ty, "i32x4.extadds.val2.bitcast")?;
        let val = self.builder.build_int_add(val1, val2, "i32x4.extadds")?;
        self.build_bitcast_and_push_v128(val, "i32x4.extadds.bitcast")
    }

    fn visit_i32x4_extadd_pairwise_i16x8_u(&mut self) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i16_type().vec_type(8), "i32x4.extaddu")?;
        let mut odd_mask = vec![];
        let mut even_mask = vec![];
        for i in 0..8 {
            if i % 2 == 0 {
                even_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            } else {
                odd_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            }
        }
        let odd_mask = VectorType::const_vector(&odd_mask);
        let even_mask = VectorType::const_vector(&even_mask);
        let val1 = self
            .builder
            .build_shuffle_vector(val, val, even_mask, "i32x4.extaddu.val1")?;
        let val2 = self
            .builder
            .build_shuffle_vector(val, val, odd_mask, "i32x4.extaddu.val2")?;
        let val1 = self
            .builder
            .build_int_z_extend(val1, ty, "i32x4.extaddu.val1.bitcast")?;
        let val2 = self
            .builder
            .build_int_z_extend(val2, ty, "i32x4.extaddu.val2.bitcast")?;
        let val = self.builder.build_int_add(val1, val2, "i32x4.extaddu")?;
        self.build_bitcast_and_push_v128(val, "i32x4.extaddu.bitcast")
    }

    fn visit_i32x4_abs(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(vec_ty, "i32x4.abs.val")?;
        let abs = Intrinsic::find("llvm.abs").context("llvm.abs")?;
        let abs = abs
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.abs.i32x4")?;
        let is_int_min_posion = self.ctx.bool_type().const_zero();
        let val =
            self.builder
                .build_call(abs, &[val.into(), is_int_min_posion.into()], "i32x4.abs")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.abs.bitcast")
    }

    fn visit_i32x4_neg(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.i32_type().vec_type(4), "i32x4.neg.val")?;
        let val = self.builder.build_int_neg(val, "i32x4.neg")?;
        self.build_bitcast_and_push_v128(val, "i32x4.neg.bitcast")
    }

    fn visit_i32x4_all_true(&mut self) -> Self::Output {
        self.build_v128_all_true(self.ctx.i32_type().vec_type(4))
    }

    fn visit_i32x4_bitmask(&mut self) -> Self::Output {
        self.build_v128_bitmask(self.ctx.i32_type().vec_type(4))
    }

    fn visit_i32x4_extend_low_i16x8_s(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i16_type(), self.ctx.i32_type(), 128, true, true)
    }

    fn visit_i32x4_extend_high_i16x8_s(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i16_type(), self.ctx.i32_type(), 128, false, true)
    }

    fn visit_i32x4_extend_low_i16x8_u(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i16_type(), self.ctx.i32_type(), 128, true, false)
    }

    fn visit_i32x4_extend_high_i16x8_u(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i16_type(), self.ctx.i32_type(), 128, false, false)
    }

    fn visit_i32x4_shl(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i32_type().vec_type(4), true, false)
    }

    fn visit_i32x4_shr_s(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i32_type().vec_type(4), false, true)
    }

    fn visit_i32x4_shr_u(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i32_type().vec_type(4), false, false)
    }

    fn visit_i32x4_add(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "i32x4.add.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "i32x4.add.val1")?;
        let val = self.builder.build_int_add(val1, val2, "i32x4.add")?;
        self.build_bitcast_and_push_v128(val, "i32x4.add.bitcast")
    }

    fn visit_i32x4_sub(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "i32x4.sub.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "i32x4.sub.val1")?;
        let val = self.builder.build_int_sub(val1, val2, "i32x4.sub")?;
        self.build_bitcast_and_push_v128(val, "i32x4.sub.bitcast")
    }

    fn visit_i32x4_mul(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "i32x4.mul.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "ix4.mul.val1")?;
        let val = self.builder.build_int_mul(val1, val2, "i32x4.mul")?;
        self.build_bitcast_and_push_v128(val, "i32x4.mul.bitcast")
    }

    fn visit_i32x4_min_s(&mut self) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i32x4.min_s.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i32x4.min_s.val1")?;
        let smin = Intrinsic::find("llvm.smin").context("llvm.smin")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.smin.i32x4")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i32x4.min_s")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.min_s.bitcast")
    }

    fn visit_i32x4_min_u(&mut self) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i32x4.min_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i32x4.min_u.val1")?;
        let smin = Intrinsic::find("llvm.umin").context("llvm.umin")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.umin.i32x4")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i32x4.min_u")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.min_u.bitcast")
    }

    fn visit_i32x4_max_s(&mut self) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i32x4.max_s.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i32x4.max_s.val1")?;
        let smin = Intrinsic::find("llvm.smax").context("llvm.smax")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.smax.i32x4")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i32x4.max_s")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.max_s.bitcast")
    }

    fn visit_i32x4_max_u(&mut self) -> Self::Output {
        let ty = self.ctx.i32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i32x4.max_u.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i32x4.max_u.val1")?;
        let smin = Intrinsic::find("llvm.umax").context("llvm.umax")?;
        let smin = smin
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.umax.i32x4")?;
        let val = self
            .builder
            .build_call(smin, &[val1.into(), val2.into()], "i32x4.max_u")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.max_u.bitcast")
    }

    fn visit_i32x4_dot_i16x8_s(&mut self) -> Self::Output {
        let ty = self.ctx.i16_type().vec_type(8);
        let ty2 = self.ctx.i32_type().vec_type(8);
        let val2 = self.build_pop_v128_and_bitcast(ty, "i32x4.dot.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "i32x4.dot.val1")?;
        let val2 = self
            .builder
            .build_int_s_extend(val2, ty2, "i32x4.dot.val2.sext")?;
        let val1 = self
            .builder
            .build_int_s_extend(val1, ty2, "i32x4.dot.val1.sext")?;
        let val = self.builder.build_int_mul(val1, val2, "i32x4.dot.mul")?;
        let mut odd_mask = vec![];
        let mut even_mask = vec![];
        for i in 0..8 {
            if i % 2 == 0 {
                even_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            } else {
                odd_mask.push(self.ctx.i32_type().const_int(i as u64, false));
            }
        }
        let even_mask = VectorType::const_vector(&even_mask);
        let odd_mask = VectorType::const_vector(&odd_mask);
        let val1 =
            self.builder
                .build_shuffle_vector(val, val, even_mask, "i32x4.dot.val.shuffle1")?;
        let val2 =
            self.builder
                .build_shuffle_vector(val, val, odd_mask, "i32x4.dot.val.shuffle2")?;
        let val = self.builder.build_int_add(val1, val2, "i32x4.dot.add")?;
        self.build_bitcast_and_push_v128(val, "i32x4.dot.bitcast")
    }

    fn visit_i32x4_extmul_low_i16x8_s(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i16_type(), self.ctx.i32_type(), 128, true, true)
    }

    fn visit_i32x4_extmul_high_i16x8_s(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i16_type(), self.ctx.i32_type(), 128, false, true)
    }

    fn visit_i32x4_extmul_low_i16x8_u(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i16_type(), self.ctx.i32_type(), 128, true, false)
    }

    fn visit_i32x4_extmul_high_i16x8_u(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i16_type(), self.ctx.i32_type(), 128, false, false)
    }

    fn visit_i64x2_abs(&mut self) -> Self::Output {
        let vec_ty = self.ctx.i64_type().vec_type(2);
        let val = self.frame_pop().context("i64x2.abs.val")?.get_v128()?;
        let abs = Intrinsic::find("llvm.abs").context("llvm.abs")?;
        let abs = abs
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.abs.i64x2")?;
        let is_int_min_posion = self.ctx.bool_type().const_zero();
        let val =
            self.builder
                .build_call(abs, &[val.into(), is_int_min_posion.into()], "i64x2.abs")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_i64x2_neg(&mut self) -> Self::Output {
        let val = self.frame_pop().context("i64x2.neg.val")?.get_v128()?;
        let val = self.builder.build_int_neg(val, "i64x2.neg")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_i64x2_all_true(&mut self) -> Self::Output {
        self.build_v128_all_true(self.ctx.i64_type().vec_type(2))
    }

    fn visit_i64x2_bitmask(&mut self) -> Self::Output {
        self.build_v128_bitmask(self.ctx.i64_type().vec_type(2))
    }

    fn visit_i64x2_extend_low_i32x4_s(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i32_type(), self.ctx.i64_type(), 128, true, true)
    }

    fn visit_i64x2_extend_high_i32x4_s(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i32_type(), self.ctx.i64_type(), 128, false, true)
    }

    fn visit_i64x2_extend_low_i32x4_u(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i32_type(), self.ctx.i64_type(), 128, true, false)
    }

    fn visit_i64x2_extend_high_i32x4_u(&mut self) -> Self::Output {
        self.build_v128_extend(self.ctx.i32_type(), self.ctx.i64_type(), 128, false, false)
    }

    fn visit_i64x2_shl(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i64_type().vec_type(2), true, false)
    }

    fn visit_i64x2_shr_s(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i64_type().vec_type(2), false, true)
    }

    fn visit_i64x2_shr_u(&mut self) -> Self::Output {
        self.build_v128_bit_shift(self.ctx.i64_type().vec_type(2), false, false)
    }

    fn visit_i64x2_add(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64x2.add.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("i64x2.add.val1")?.get_v128()?;
        let val = self.builder.build_int_add(val1, val2, "i64x2.add")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_i64x2_sub(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64x2.sub.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("i64x2.sub.val1")?.get_v128()?;
        let val = self.builder.build_int_sub(val1, val2, "i64x2.sub")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_i64x2_mul(&mut self) -> Self::Output {
        let val2 = self.frame_pop().context("i64x2.mul.val2")?.get_v128()?;
        let val1 = self.frame_pop().context("i64x2.mul.val1")?.get_v128()?;
        let val = self.builder.build_int_mul(val1, val2, "i64x2.mul")?;
        self.frame_push(FrameValue::V128(val));
        Ok(())
    }

    fn visit_i64x2_extmul_low_i32x4_s(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i32_type(), self.ctx.i64_type(), 128, true, true)
    }

    fn visit_i64x2_extmul_high_i32x4_s(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i32_type(), self.ctx.i64_type(), 128, false, true)
    }

    fn visit_i64x2_extmul_low_i32x4_u(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i32_type(), self.ctx.i64_type(), 128, true, false)
    }

    fn visit_i64x2_extmul_high_i32x4_u(&mut self) -> Self::Output {
        self.build_v128_extmul(self.ctx.i32_type(), self.ctx.i64_type(), 128, false, false)
    }

    fn visit_f32x4_ceil(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "f32x4.ceil")?;
        let ceil = Intrinsic::find("llvm.ceil").context("llvm.ceil")?;
        let ceil = ceil
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.ceil.f32x4")?;
        let val = self.builder.build_call(ceil, &[val.into()], "f32x4.ceil")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.ceil.bitcast")
    }

    fn visit_f32x4_floor(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "f32x4.floor")?;
        let floor = Intrinsic::find("llvm.floor").context("llvm.floor")?;
        let floor = floor
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.floor.f32x4")?;
        let val = self
            .builder
            .build_call(floor, &[val.into()], "f32x4.floor")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.floor.bitcast")
    }

    fn visit_f32x4_trunc(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "f32x4.trunc")?;
        let trunc = Intrinsic::find("llvm.trunc").context("llvm.trunc")?;
        let trunc = trunc
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.trunc.f32x4")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "f32x4.trunc")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.trunc.bitcast")
    }

    fn visit_f32x4_nearest(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "f32x4.nearest")?;
        let nearest = Intrinsic::find("llvm.rint").context("llvm.rint")?;
        let nearest = nearest
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.rint.f32x4")?;
        let val = self
            .builder
            .build_call(nearest, &[val.into()], "f32x4.nearest")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.nearest.bitcast")
    }

    fn visit_f32x4_abs(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "f32x4.abs")?;
        let fabs = Intrinsic::find("llvm.fabs").context("llvm.fabs")?;
        let fabs = fabs
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.fabs.f32x4")?;
        let val = self.builder.build_call(fabs, &[val.into()], "f32x4.abs")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.abs.bitcast")
    }

    fn visit_f32x4_neg(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.f32_type().vec_type(4), "f32x4.neg.val")?;
        let val = self.builder.build_float_neg(val, "f32x4.neg")?;
        self.build_bitcast_and_push_v128(val, "f32x4.neg.bitcast")
    }

    fn visit_f32x4_sqrt(&mut self) -> Self::Output {
        let vec_ty = self.ctx.f32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.sqrt.val")?;
        let sqrt = Intrinsic::find("llvm.sqrt").context("llvm.sqrt.f32x4")?;
        let sqrt = sqrt
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.sqrt.f32x4")?;
        let val = self.builder.build_call(sqrt, &[val.into()], "f32x4.sqrt")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.sqrt.bitcast")
    }

    fn visit_f32x4_add(&mut self) -> Self::Output {
        let vec_ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.add.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.add.val1")?;
        let val = self.builder.build_float_add(val1, val2, "f32x4.add")?;
        self.build_bitcast_and_push_v128(val, "f32x4.add.bitcast")
    }

    fn visit_f32x4_sub(&mut self) -> Self::Output {
        let vec_ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.sub.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.sub.val1")?;
        let val = self.builder.build_float_sub(val1, val2, "f32x4.sub")?;
        self.build_bitcast_and_push_v128(val, "f32x4.sub.bitcast")
    }

    fn visit_f32x4_mul(&mut self) -> Self::Output {
        let vec_ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.mul.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.mul.val1")?;
        let val = self.builder.build_float_mul(val1, val2, "f32x4.mul")?;
        self.build_bitcast_and_push_v128(val, "f32x4.mul.bitcast")
    }

    fn visit_f32x4_div(&mut self) -> Self::Output {
        let vec_ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.div.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(vec_ty, "f32x4.div.val1")?;
        let val = self.builder.build_float_div(val1, val2, "f32x4.div")?;
        self.build_bitcast_and_push_v128(val, "f32x4.div.bitcast")
    }

    fn visit_f32x4_min(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f32x4.min.rhs")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f32x4.min.lhs")?;
        let min = Intrinsic::find("llvm.minimum").context("llvm.minimum")?;
        let min = min
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.minimum.f32x4")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f32x4.min")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let val = self
            .check_float_nan_quite_bit(val, false, true)?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.min.bitcast")
    }

    fn visit_f32x4_max(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f32x4.max.rhs")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f32x4.max.lhs")?;
        let min = Intrinsic::find("llvm.maximum").context("llvm.maximum")?;
        let min = min
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.maximum.f32x4")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f32x4.max")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let val = self
            .check_float_nan_quite_bit(val, false, true)?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.max.bitcast")
    }

    fn visit_f32x4_pmin(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f32x4.pmin.rhs")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f32x4.pmin.lhs")?;
        // The result will be false if either of them is NAN or val2 >= val1
        let cond =
            self.builder
                .build_float_compare(FloatPredicate::OLT, val2, val1, "f32x4.pmin.fcmp")?;
        let val = self
            .builder
            .build_select(cond, val2, val1, "f32x4.pmin.select")?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.pmin.bitcast")
    }

    fn visit_f32x4_pmax(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f32x4.pmax.rhs")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f32x4.pmax.lhs")?;
        // The result will be false if either of them is NAN or val2 >= val1
        let cond =
            self.builder
                .build_float_compare(FloatPredicate::OGT, val2, val1, "f32x4.pmax.fcmp")?;
        let val = self
            .builder
            .build_select(cond, val2, val1, "f32x4.pmax.select")?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f32x4.pmax.bitcast")
    }

    fn visit_f64x2_ceil(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "f64x2.ceil")?;
        let ceil = Intrinsic::find("llvm.ceil").context("llvm.ceil")?;
        let ceil = ceil
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.ceil.f32x4")?;
        let val = self.builder.build_call(ceil, &[val.into()], "f64x2.ceil")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.ceil.bitcast")
    }

    fn visit_f64x2_floor(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "f64x2.floor")?;
        let floor = Intrinsic::find("llvm.floor").context("llvm.floor")?;
        let floor = floor
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.floor.f64x2")?;
        let val = self
            .builder
            .build_call(floor, &[val.into()], "f64x2.floor")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.floor.bitcast")
    }

    fn visit_f64x2_trunc(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "f64x2.trunc")?;
        let trunc = Intrinsic::find("llvm.trunc").context("llvm.trunc")?;
        let trunc = trunc
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.trunc.f64x2")?;
        let val = self
            .builder
            .build_call(trunc, &[val.into()], "f64x2.trunc")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.trunc.bitcast")
    }

    fn visit_f64x2_nearest(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "f64x2.nearest")?;
        let nearest = Intrinsic::find("llvm.rint").context("llvm.rint")?;
        let nearest = nearest
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.rint.f64x2")?;
        let val = self
            .builder
            .build_call(nearest, &[val.into()], "f64x2.nearest")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.nearest.bitcast")
    }

    fn visit_f64x2_abs(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "f64x2.abs")?;
        let fabs = Intrinsic::find("llvm.fabs").context("llvm.fabs")?;
        let fabs = fabs
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.fabs.f64x2")?;
        let val = self.builder.build_call(fabs, &[val.into()], "f64x2.abs")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.abs.bitcast")
    }

    fn visit_f64x2_neg(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.f64_type().vec_type(2), "f64x2.neg.val")?;
        let val = self.builder.build_float_neg(val, "f64x2.neg")?;
        self.build_bitcast_and_push_v128(val, "f64x2.neg.bitcast")
    }

    fn visit_f64x2_sqrt(&mut self) -> Self::Output {
        let vec_ty = self.ctx.f64_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(vec_ty, "f64x2.sqrt.val")?;
        let sqrt = Intrinsic::find("llvm.sqrt").context("llvm.sqrt.f64x2")?;
        let sqrt = sqrt
            .get_declaration(&self.module, &[vec_ty.into()])
            .context("llvm.sqrt.f64x2")?;
        let val = self.builder.build_call(sqrt, &[val.into()], "f64x2.sqrt")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.sqrt.bitcast")
    }

    fn visit_f64x2_add(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.add.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.add.val1")?;
        let val = self.builder.build_float_add(val1, val2, "f64x2.add")?;
        self.build_bitcast_and_push_v128(val, "f64x2.add.bitcast")
    }

    fn visit_f64x2_sub(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.sub.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.sub.val1")?;
        let val = self.builder.build_float_sub(val1, val2, "f64x2.sub")?;
        self.build_bitcast_and_push_v128(val, "f64x2.sub.bitcast")
    }

    fn visit_f64x2_mul(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.mul.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.mul.val1")?;
        let val = self.builder.build_float_mul(val1, val2, "f64x2.mul")?;
        self.build_bitcast_and_push_v128(val, "f64x2.mul.bitcast")
    }

    fn visit_f64x2_div(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.div.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.div.val1")?;
        let val = self.builder.build_float_div(val1, val2, "f64x2.div")?;
        self.build_bitcast_and_push_v128(val, "f64x2.div.bitcast")
    }

    fn visit_f64x2_min(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.min.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.min.val1")?;
        let min = Intrinsic::find("llvm.minimum").context("llvm.minimum")?;
        let min = min
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.minimum.f64x2")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f64x2.min")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let val = self
            .check_float_nan_quite_bit(val, true, true)?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.min.bitcast")
    }

    fn visit_f64x2_max(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.max.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.max.val1")?;
        let min = Intrinsic::find("llvm.maximum").context("llvm.maximum")?;
        let min = min
            .get_declaration(&self.module, &[ty.into()])
            .context("llvm.maximum.f64x2")?;
        let val = self
            .builder
            .build_call(min, &[val1.into(), val2.into()], "f64x2.max")?;
        let val = val
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let val = self
            .check_float_nan_quite_bit(val, true, true)?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.max.bitcast")
    }

    fn visit_f64x2_pmin(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.pmin.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.pmin.val1")?;
        // The result will be false if either of them is NAN or val2 >= val1
        let cond =
            self.builder
                .build_float_compare(FloatPredicate::OLT, val2, val1, "f64x2.pmin.fcmp")?;
        let val = self
            .builder
            .build_select(cond, val2, val1, "f64x2.pmin.select")?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.pmin.bitcast")
    }

    fn visit_f64x2_pmax(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let val2 = self.build_pop_v128_and_bitcast(ty, "f64x2.pmax.val2")?;
        let val1 = self.build_pop_v128_and_bitcast(ty, "f64x2.pmax.val1")?;
        // The result will be false if either of them is NAN or val2 >= val1
        let cond =
            self.builder
                .build_float_compare(FloatPredicate::OGT, val2, val1, "f64x2.pmax.fcmp")?;
        let val = self
            .builder
            .build_select(cond, val2, val1, "f64x2.pmax.select")?
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "f64x2.pmax.bitcast")
    }

    fn visit_i32x4_trunc_sat_f32x4_s(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let ty2 = self.ctx.i32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "i32x4.truncsats")?;
        let fptosi = Intrinsic::find("llvm.fptosi.sat").context("llvm.fptosi.sat")?;
        let fptosi = fptosi
            .get_declaration(&self.module, &[ty2.into(), ty.into()])
            .context("llvm.fptosi.i32x4.f32x4")?;
        let val = self
            .builder
            .build_call(fptosi, &[val.into()], "i32x4.truncsats.call_intrinsic")?
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.truncsats.bitcast")
    }

    fn visit_i32x4_trunc_sat_f32x4_u(&mut self) -> Self::Output {
        let ty = self.ctx.f32_type().vec_type(4);
        let ty2 = self.ctx.i32_type().vec_type(4);
        let val = self.build_pop_v128_and_bitcast(ty, "i32x4.truncsatu")?;
        let fptosu = Intrinsic::find("llvm.fptoui.sat").context("llvm.fptoui.sat")?;
        let fptosu = fptosu
            .get_declaration(&self.module, &[ty2.into(), ty.into()])
            .context("llvm.fptoui.i32x4.f32x4")?;
        let val = self
            .builder
            .build_call(fptosu, &[val.into()], "i32x4.truncsatu.call_intrinsic")?
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        self.build_bitcast_and_push_v128(val, "i32x4.truncsatu.bitcast")
    }

    fn visit_f32x4_convert_i32x4_s(&mut self) -> Self::Output {
        let val = self
            .build_pop_v128_and_bitcast(self.ctx.i32_type().vec_type(4), "f32x4.convert_i32x4_s")?;
        let float = self.builder.build_signed_int_to_float(
            val,
            self.ctx.f32_type().vec_type(4),
            "f32x4.convert_i32x4_s",
        )?;
        self.build_bitcast_and_push_v128(float, "f32x4.convert_i32x4_s.bitcast")
    }

    fn visit_f32x4_convert_i32x4_u(&mut self) -> Self::Output {
        let val = self
            .build_pop_v128_and_bitcast(self.ctx.i32_type().vec_type(4), "f32x4.convert_i32x4_u")?;
        let float = self.builder.build_unsigned_int_to_float(
            val,
            self.ctx.f32_type().vec_type(4),
            "f32x4.convert_i32x4_u",
        )?;
        self.build_bitcast_and_push_v128(float, "f32x4.convert_i32x4_u.bitcast")
    }

    fn visit_i32x4_trunc_sat_f64x2_s_zero(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let ty2 = self.ctx.i32_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "i32x4.truncsats")?;
        let fptosi = Intrinsic::find("llvm.fptosi.sat").context("llvm.fptosi.sat")?;
        let fptosi = fptosi
            .get_declaration(&self.module, &[ty2.into(), ty.into()])
            .context("llvm.fptosi.i32x2.f64x2")?;
        let val = self
            .builder
            .build_call(fptosi, &[val.into()], "i32x4.truncsats.call_intrinsic")?
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let zeros = VectorType::const_vector(&[self.ctx.i32_type().const_int(0u64, false); 2]);
        let mask = vec![
            self.ctx.i32_type().const_int(0u64, false),
            self.ctx.i32_type().const_int(1u64, false),
            self.ctx.i32_type().const_int(2u64, false),
            self.ctx.i32_type().const_int(3u64, false),
        ];
        let mask = VectorType::const_vector(&mask);
        let val = self
            .builder
            .build_shuffle_vector(val, zeros, mask, "i32x4.truncsats.shuffle")?;
        self.build_bitcast_and_push_v128(val, "i32x4.truncsats.bitcast")
    }

    fn visit_i32x4_trunc_sat_f64x2_u_zero(&mut self) -> Self::Output {
        let ty = self.ctx.f64_type().vec_type(2);
        let ty2 = self.ctx.i32_type().vec_type(2);
        let val = self.build_pop_v128_and_bitcast(ty, "i32x4.truncsatu")?;
        let fptosi = Intrinsic::find("llvm.fptoui.sat").context("llvm.fptoui.sat")?;
        let fptosi = fptosi
            .get_declaration(&self.module, &[ty2.into(), ty.into()])
            .context("llvm.fptoui.i32x2.f64x2")?;
        let val = self
            .builder
            .build_call(fptosi, &[val.into()], "i32x4.truncsatu.call_intrinsic")?
            .try_as_basic_value()
            .expect_left("non void func")
            .into_vector_value();
        let zeros = VectorType::const_vector(&[self.ctx.i32_type().const_int(0u64, false); 2]);
        let mask = vec![
            self.ctx.i32_type().const_int(0u64, false),
            self.ctx.i32_type().const_int(1u64, false),
            self.ctx.i32_type().const_int(2u64, false),
            self.ctx.i32_type().const_int(3u64, false),
        ];
        let mask = VectorType::const_vector(&mask);
        let val = self
            .builder
            .build_shuffle_vector(val, zeros, mask, "i32x4.truncsatu.shuffle")?;
        self.build_bitcast_and_push_v128(val, "i32x4.truncsatu.bitcast")
    }

    fn visit_f64x2_convert_low_i32x4_s(&mut self) -> Self::Output {
        let val = self.build_pop_v128_and_bitcast(
            self.ctx.i32_type().vec_type(4),
            "f64x2.convert_low_i32x4_s",
        )?;
        let mask = VectorType::const_vector(&[
            self.ctx.i32_type().const_int(0, false),
            self.ctx.i32_type().const_int(1, false),
        ]);
        let val = self.builder.build_shuffle_vector(
            val,
            val,
            mask,
            "f64x2.convert_low_i32x4_s.shuffle_vec",
        )?;
        let float = self.builder.build_signed_int_to_float(
            val,
            self.ctx.f64_type().vec_type(2),
            "f64x2.convert_low_i32x4_s",
        )?;
        self.build_bitcast_and_push_v128(float, "f64x2.convert_low_i32x4_s.bitcast")
    }

    fn visit_f64x2_convert_low_i32x4_u(&mut self) -> Self::Output {
        let val = self.build_pop_v128_and_bitcast(
            self.ctx.i32_type().vec_type(4),
            "f64x2.convert_low_i32x4_u",
        )?;
        let mask = VectorType::const_vector(&[
            self.ctx.i32_type().const_int(0, false),
            self.ctx.i32_type().const_int(1, false),
        ]);
        let val = self.builder.build_shuffle_vector(
            val,
            val,
            mask,
            "f64x2.convert_low_i32x4_u.shuffle_vec",
        )?;
        let float = self.builder.build_unsigned_int_to_float(
            val,
            self.ctx.f64_type().vec_type(2),
            "f64x2.convert_low_i32x4_u",
        )?;
        self.build_bitcast_and_push_v128(float, "f64x2.convert_low_i32x4_u.bitcast")
    }

    fn visit_f32x4_demote_f64x2_zero(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.f64_type().vec_type(2), "f32x4.demote.val")?;
        let low = self.builder.build_float_trunc(
            val,
            self.ctx.f32_type().vec_type(2),
            "f32x4.demote.fptrunc",
        )?;
        let high = VectorType::const_vector(&[self.ctx.f32_type().const_float(0f64); 2]);
        let mut const_vec = vec![];
        for i in 0..4 {
            const_vec.push(self.ctx.i32_type().const_int(i as u64, false));
        }
        let mask = VectorType::const_vector(&const_vec);
        let val = self
            .builder
            .build_shuffle_vector(low, high, mask, "f32x4.demote.shuffle")?;
        self.build_bitcast_and_push_v128(val, "f32x4.demote.bitcast")
    }

    fn visit_f64x2_promote_low_f32x4(&mut self) -> Self::Output {
        let val =
            self.build_pop_v128_and_bitcast(self.ctx.f32_type().vec_type(4), "f64x2.promote.val")?;
        let mask = VectorType::const_vector(&[
            self.ctx.i32_type().const_int(0, false),
            self.ctx.i32_type().const_int(1, false),
        ]);
        let val = self
            .builder
            .build_shuffle_vector(val, val, mask, "f64x2.promote.shuffle_vec")?;
        let val = self.builder.build_float_ext(
            val,
            self.ctx.f64_type().vec_type(2),
            "f64x2.promote.fpext",
        )?;
        self.build_bitcast_and_push_v128(val, "f64x2.promote.bitcast")
    }

    // Relaxed SIMD
    fn visit_i8x16_relaxed_swizzle(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i32x4_relaxed_trunc_f32x4_s(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i32x4_relaxed_trunc_f32x4_u(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i32x4_relaxed_trunc_f64x2_s_zero(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i32x4_relaxed_trunc_f64x2_u_zero(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f32x4_relaxed_madd(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f32x4_relaxed_nmadd(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f64x2_relaxed_madd(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f64x2_relaxed_nmadd(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i8x16_relaxed_laneselect(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i16x8_relaxed_laneselect(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i32x4_relaxed_laneselect(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i64x2_relaxed_laneselect(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f32x4_relaxed_min(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f32x4_relaxed_max(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f64x2_relaxed_min(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_f64x2_relaxed_max(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i16x8_relaxed_q15mulr_s(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i16x8_relaxed_dot_i8x16_i7x16_s(&mut self) -> Self::Output {
        todo!()
    }

    fn visit_i32x4_relaxed_dot_i8x16_i7x16_add_s(&mut self) -> Self::Output {
        todo!()
    }
}
