// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::collections::HashSet;

use color_eyre::{
    eyre::{bail, ensure},
    Result,
};
use inkwell::context::Context as LLVMContext;
use wasmparser::{
    ConstExpr, Encoding, ExternalKind, FunctionBody, Operator, OperatorsReader, Parser, Payload,
    RefType, TableInit, TypeRef, ValType,
};

use crate::{
    driver::{Linkage, ParsedCodeGenOptions},
    AOTData, AOTElem, AOTGlobal, AOTTable, ModuleContext,
};

pub struct CoreWasmContext<'wasm> {
    llvm: ModuleContext<'wasm>,
    encoding: Encoder<'wasm>,
    check: PreCheckContext,
    functions: Vec<FunctionBody<'wasm>>,
    func_count: u32,
    global_count: u32,
    table_count: u32,
}

#[derive(Debug, Default)]
struct Encoder<'wasm> {
    types: wasm_encoder::TypeSection,
    imports: wasm_encoder::ImportSection,
    functions: wasm_encoder::FunctionSection,
    tables: wasm_encoder::TableSection,
    memories: wasm_encoder::MemorySection,
    globals: wasm_encoder::GlobalSection,
    exports: wasm_encoder::ExportSection,
    start: Option<wasm_encoder::StartSection>,
    elements: wasm_encoder::ElementSection,
    datas: wasm_encoder::DataSection,
    customs: Vec<wasm_encoder::CustomSection<'wasm>>,
}

impl<'wasm> Encoder<'wasm> {
    fn finish(self) -> Vec<u8> {
        let mut module = wasm_encoder::Module::new();
        module.section(&self.types);
        module.section(&self.imports);
        module.section(&self.functions);
        module.section(&self.tables);
        module.section(&self.memories);
        module.section(&self.globals);
        module.section(&self.exports);
        if let Some(start) = self.start {
            module.section(&start);
        }
        module.section(&self.elements);
        module.section(&self.datas);
        for custom in self.customs {
            module.section(&custom);
        }
        module.finish()
    }
}

impl<'wasm> CoreWasmContext<'wasm> {
    pub fn new(
        llvm_ctx: &'wasm LLVMContext,
        opt: ParsedCodeGenOptions,
        module_name: String,
    ) -> Self {
        Self {
            llvm: ModuleContext::new(llvm_ctx, opt, module_name),
            encoding: Encoder::default(),
            check: PreCheckContext::new(),
            functions: vec![],
            func_count: 0,
            global_count: 0,
            table_count: 0,
        }
    }

    pub fn parse_core_wasm_bytes(&mut self, bytes: &'wasm [u8]) -> Result<()> {
        let features = {
            use wasmparser::WasmFeatures as F;
            F::MUTABLE_GLOBAL
                | F::SATURATING_FLOAT_TO_INT
                | F::SIGN_EXTENSION
                | F::REFERENCE_TYPES
                | F::MULTI_VALUE
                | F::BULK_MEMORY
                | F::THREADS
                | F::TAIL_CALL
                | F::FLOATS
                | F::SIMD
                | F::RELAXED_SIMD
                | F::SHARED_EVERYTHING_THREADS
                | F::EXTENDED_CONST
            // TODO: FUNCTION_REFERENCES | MULTI_MEMORY | EXCEPTIONS | MEMORY64 | MEMORY_CONTROL | GC | CUSTOM_PAGE_SIZES
        };
        let mut validator = wasmparser::Validator::new_with_features(features);
        validator.validate_all(bytes)?;
        for payload in Parser::new(0).parse_all(bytes) {
            self.parse_core_wasm_section(payload?)?
        }
        Ok(())
    }

    fn parse_core_wasm_section(&mut self, payload: Payload<'wasm>) -> Result<()> {
        match payload {
            Payload::Version { num, encoding, .. } => match encoding {
                Encoding::Module => log::info!("WebAswembly core module version {}", num),
                Encoding::Component => bail!("Unexpected WebAssembly component version {}", num),
            },
            Payload::TypeSection(tys) => {
                for ty in tys {
                    let ty = ty?;
                    ensure!(
                        !ty.is_explicit_rec_group(),
                        "unimplemented phase 3 proposal: GC"
                    );
                    let ty = ty.into_types().next().unwrap().composite_type;
                    if ty.shared {
                        bail!("unimplemented phase 1 proposal: shared-everything-threads");
                    }
                    let functy = match ty.inner {
                        wasmparser::CompositeInnerType::Func(ty) => ty,
                        _ => todo!("unimplemented phase 3 proposal: GC"),
                    };
                    let mut params = vec![];
                    for &p in functy.params() {
                        params.push(p.try_into().unwrap())
                    }
                    let mut results = vec![];
                    for &r in functy.results() {
                        results.push(r.try_into().unwrap())
                    }
                    if self.llvm.types.insert(functy.clone()) {
                        self.encoding.types.function(params, results);
                    } else {
                        log::warn!("duplicate type ignored: {:?}", functy);
                    }
                }
                log::debug!("Type section parsed");
            }
            Payload::ImportSection(imports) => {
                for import in imports {
                    let import = import?;
                    let encoding_import = match import.ty {
                        TypeRef::Func(idx) => {
                            self.llvm
                                .create_import_function(idx, import.module, import.name)?;
                            self.func_count += 1;
                            wasm_encoder::EntityType::Function(
                                self.llvm.types.map_type(idx).get32(),
                            )
                        }
                        TypeRef::Memory(memory) => {
                            self.llvm.create_memory(memory, true)?;
                            wasm_encoder::EntityType::Memory(memory.into())
                        }
                        TypeRef::Global(global) => {
                            self.llvm.create_import_global(&global)?;
                            self.global_count += 1;
                            wasm_encoder::EntityType::Global(global.try_into().unwrap())
                        }
                        TypeRef::Table(table) => {
                            self.llvm.create_import_table(&table)?;
                            self.check.tables_growable.insert(self.table_count);
                            self.table_count += 1;
                            wasm_encoder::EntityType::Table(table.try_into().unwrap())
                        }
                        _ => todo!("unimplemented import type: Tag"), // TODO: tag
                    };
                    self.encoding
                        .imports
                        .import(import.module, import.name, encoding_import);
                }
                log::debug!("Import section parsed");
            }
            Payload::FunctionSection(funcs) => {
                for func in funcs {
                    let func_type_index = func?;
                    let maped_type_index = self.llvm.types.map_type(func_type_index);
                    self.llvm.create_next_function(maped_type_index)?;
                    self.encoding.functions.function(maped_type_index.get32());
                }
                log::debug!("Function section parsed");
            }
            Payload::TableSection(tables) => {
                for table in tables {
                    let table = table?;
                    self.llvm.create_table(&table)?;
                    self.table_count += 1;
                    if let TableInit::Expr(constexpr) = table.init {
                        todo!("function references is not yet supported");
                        // function-references:
                        // Add an optional initializer expression to table definitions,
                        // for element types that do not have an implicit default value.

                        // encoding_tables
                        // .table_with_init(table.ty.try_into().unwrap(), &constexpr.try_into()?);
                    } else {
                        self.encoding.tables.table(table.ty.try_into().unwrap());
                    }
                }
                log::debug!("Table section parsed");
            }
            Payload::MemorySection(memories) => {
                for mem in memories {
                    let mem = mem?;
                    self.llvm.create_memory(mem, false)?;
                    self.encoding.memories.memory(wasm_encoder::MemoryType {
                        minimum: mem.initial,
                        maximum: mem.maximum,
                        memory64: mem.memory64,
                        shared: mem.shared,
                        page_size_log2: mem.page_size_log2,
                    });
                }
                log::debug!("Memory section parsed");
            }
            Payload::TagSection(_) => {
                todo!("WebAssembly Tag is not supported")
            }
            Payload::GlobalSection(globals) => {
                for global in globals {
                    let global = global?;
                    self.llvm.create_global(&global)?;
                    if global.ty.content_type == ValType::FUNCREF {
                        self.check
                            .visit_global_const_expr(global.init_expr.clone())?;
                    }
                    self.global_count += 1;
                    self.encoding
                        .globals
                        .global(global.ty.try_into().unwrap(), &global.init_expr.try_into()?);
                }
                log::debug!("Global section parsed");
            }
            Payload::ExportSection(exports) => {
                for export in exports {
                    let export = export?;
                    self.llvm.setup_export(&export)?;
                    if export.kind == ExternalKind::Table {
                        self.check.tables_growable.insert(export.index);
                    }
                    self.encoding
                        .exports
                        .export(export.name, export.kind.into(), export.index);
                }
                log::debug!("Export section parsed");
            }
            Payload::StartSection { func, .. } => {
                self.llvm.vmctx.start_func = Some(func);
                self.encoding.start = Some(wasm_encoder::StartSection {
                    function_index: func,
                });
                log::debug!("Start section parsed");
            }
            Payload::ElementSection(elems) => {
                for elem in elems {
                    let elem = elem?;
                    let encoding_const_expr: wasm_encoder::ConstExpr;
                    let encoding_funcs: Vec<u32>;
                    let mut encoding_exprs: Vec<wasm_encoder::ConstExpr>;
                    let len;
                    self.encoding
                        .elements
                        .segment(wasm_encoder::ElementSegment {
                            mode: match elem.kind.clone() {
                                wasmparser::ElementKind::Active {
                                    table_index,
                                    offset_expr,
                                } => {
                                    encoding_const_expr = offset_expr.try_into()?;
                                    wasm_encoder::ElementMode::Active {
                                        table: table_index,
                                        offset: &encoding_const_expr,
                                    }
                                }
                                wasmparser::ElementKind::Declared => {
                                    wasm_encoder::ElementMode::Declared
                                }
                                wasmparser::ElementKind::Passive => {
                                    wasm_encoder::ElementMode::Passive
                                }
                            },
                            elements: match elem.items {
                                wasmparser::ElementItems::Functions(funcs) => {
                                    encoding_funcs = funcs.into_iter().try_collect()?;
                                    len = encoding_funcs.len() as u32;
                                    wasm_encoder::Elements::Functions(&encoding_funcs)
                                }
                                wasmparser::ElementItems::Expressions(ty, exprs) => {
                                    encoding_exprs = vec![];
                                    for e in exprs {
                                        let e = e?;
                                        self.check.visit_elem_const_expr(
                                            e.clone(),
                                            &self.llvm.vmctx.globals,
                                        )?;
                                        encoding_exprs.push(e.try_into()?)
                                    }
                                    len = encoding_exprs.len() as u32;
                                    wasm_encoder::Elements::Expressions(
                                        ty.try_into().unwrap(),
                                        &encoding_exprs,
                                    )
                                }
                            },
                        });
                    self.llvm.vmctx.elems.push(AOTElem {
                        kind: elem.kind,
                        len,
                    });
                }
                log::debug!("Element section parsed");
            }
            Payload::DataCountSection { count, .. } => {
                self.llvm.vmctx.datas_count = count;
                log::debug!("Data sections parsed");
            }
            Payload::CodeSectionStart { count, size, .. } => {
                log::debug!("CodeSection: {} functions, {} bytes", count, size);
            }
            Payload::CodeSectionEntry(code) => {
                self.functions.push(code.clone());
            }
            Payload::DataSection(datas) => {
                for data in datas {
                    let data = data?;
                    self.llvm.vmctx.datas.push(AOTData {
                        kind: data.kind.clone(),
                        len: data.data.len() as u32,
                    });
                    let constexpr;
                    self.encoding.datas.segment(wasm_encoder::DataSegment {
                        mode: match data.kind {
                            wasmparser::DataKind::Active {
                                memory_index,
                                offset_expr,
                            } => {
                                constexpr = offset_expr.try_into()?;
                                wasm_encoder::DataSegmentMode::Active {
                                    memory_index,
                                    offset: &constexpr,
                                }
                            }
                            wasmparser::DataKind::Passive => wasm_encoder::DataSegmentMode::Passive,
                        },
                        data: data.data.to_owned(),
                    });
                }
                log::debug!("DataSection parsed")
            }
            Payload::CustomSection(custom) => {
                let name = custom.name();
                if name.starts_with(".debug_") {
                    log::info!("CustomSection: {name} ignored") // convert to ELF dwarf?
                } else if name == "producers" {
                    log::info!("CustomSection: {name} ignored") // print it? check SDK?
                } else if name == "target_features" {
                    log::info!("CustomSection: {name} ignored") // check feature not implemented
                } else if name == "name" {
                    log::info!("CustomSection: {name} ignored") // check feature not implemented
                } else {
                    log::info!("CustomSection: {name} encoded");
                    self.encoding.customs.push(wasm_encoder::CustomSection {
                        name: custom.name().into(),
                        data: custom.data().into(),
                    });
                }
            }
            Payload::End(..) => {
                log::info!("Parsing WebAssembly core module completed");
                self.compile()?;
            }
            p => todo!("unknown section: {:?}", p),
        }
        Ok(())
    }

    fn compile(&mut self) -> Result<()> {
        for func in &self.functions {
            let ops = func.get_operators_reader()?;
            self.check.visit_operator(ops.clone())?;
        }
        self.check.fill_table(&self.llvm.vmctx.tables);
        if self.check.need_ref_func {
            bail!("ref.func is not supported, pass --enable-funcref to enable it");
        }
        self.llvm.finish_vmctx_setup()?;
        let mut have_wtoa = vec![false; self.llvm.types.len()];
        for (i, fty) in self.llvm.types.iter().enumerate() {
            // wasm to array trampoline will be generated for all type
            // host can get export function and non export function from table
            self.llvm.create_array_to_wasm_trampoline(i, fty)?;
        }
        for impfunc in self.llvm.vmctx.import_funcs.iter() {
            if impfunc.linkage == Linkage::FuncRef {
                // wasm to array trampoline will be generated if a type is used in import function
                // host can set function value for func table, but array call don't work because
                // js api don't declare the wasm type for js function
                have_wtoa[impfunc.ty_index.get()] = true;
            }
        }
        for (idx, (have, ty)) in have_wtoa
            .into_iter()
            .zip(self.llvm.types.iter())
            .enumerate()
        {
            if have {
                self.llvm.create_wasm_to_array_trampoline(idx, ty)?;
            }
        }
        self.llvm.compile_init_function()?;
        log::info!("Compile init function completed");
        for func in &self.functions {
            let locals = func.get_locals_reader()?;
            let ops = func.get_operators_reader()?;
            self.llvm.compile_function(locals, ops)?;
            log::debug!(
                "Function compiled: func{} {:?}",
                self.func_count,
                &self.llvm.funcs[self.llvm.current - 1].ty
            );
            self.func_count += 1;
        }
        log::info!("Compile functions completed");
        Ok(())
    }

    pub fn finish(self) -> (inkwell::module::Module<'wasm>, Vec<u8>) {
        let module = self.llvm.module;
        let encoded = self.encoding.finish();
        (module, encoded)
    }
}

#[derive(Debug, Default)]
pub struct PreCheckContext {
    /// have ref.func or table.get
    need_ref_func: bool,
    /// have table.grow $t or import or export
    tables_growable: HashSet<u32>,
    /// have table.get
    tables_get: HashSet<u32>,
    /// need stable address
    funcs: HashSet<u32>,
}

impl PreCheckContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visit_global_const_expr<'wasm>(&mut self, expr: ConstExpr<'wasm>) -> Result<()> {
        let mut ops = expr.get_operators_reader();
        while !ops.eof() {
            let op = ops.read()?;
            match op {
                Operator::RefFunc { function_index } => {
                    self.need_ref_func = true;
                    self.funcs.insert(function_index);
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn visit_elem_const_expr<'wasm>(
        &mut self,
        expr: ConstExpr<'wasm>,
        global: &[AOTGlobal],
    ) -> Result<()> {
        let mut ops = expr.get_operators_reader();
        while !ops.eof() {
            let op = ops.read()?;
            match op {
                Operator::GlobalGet { global_index } => {
                    if let AOTGlobal::Defined(global) = &global[global_index as usize] {
                        if global.ty.as_reference_type() == Some(RefType::FUNCREF) {
                            self.need_ref_func = true;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn visit_operator(&mut self, mut ops: OperatorsReader) -> Result<()> {
        while !ops.eof() {
            let op = ops.read()?;
            match op {
                Operator::TableGet { table } => {
                    self.tables_get.insert(table);
                }
                Operator::TableAtomicGet { table_index, .. } => {
                    self.tables_get.insert(table_index);
                }
                Operator::TableGrow { table } => {
                    self.tables_growable.insert(table);
                }
                Operator::RefFunc { function_index } => {
                    self.need_ref_func = true;
                    self.funcs.insert(function_index);
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn fill_table(&mut self, table: &[AOTTable]) {
        let mut to_remove = vec![];
        for t in &self.tables_get {
            if table[*t as usize].ty != RefType::FUNCREF {
                to_remove.push(*t);
            }
        }
        for t in to_remove {
            self.tables_get.remove(&t);
        }
        if !self.tables_get.is_empty() {
            self.need_ref_func = true;
        }
    }
}
