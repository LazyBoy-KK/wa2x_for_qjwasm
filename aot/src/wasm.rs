/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

use color_eyre::{eyre::bail, Result};
use inkwell::context::Context as LLVMContext;
use wasmparser::{Encoding, Parser, Payload, TableInit, TypeRef};

use crate::ModuleContext;

pub struct CoreWasmContext<'wasm> {
    llvm: ModuleContext<'wasm>,
    encoding: wasm_encoder::Module,
    func_count: u32,
    global_count: u32,
    table_count: u32,
}

impl<'wasm> CoreWasmContext<'wasm> {
    pub fn new(llvm_ctx: &'wasm LLVMContext, module_name: String) -> Self {
        Self {
            llvm: ModuleContext::new(llvm_ctx, module_name),
            encoding: wasm_encoder::Module::new(),
            func_count: 0,
            global_count: 0,
            table_count: 0,
        }
    }

    pub fn parse_core_wasm_bytes(&mut self, bytes: &'wasm [u8]) -> Result<()> {
        for payload in Parser::new(0).parse_all(bytes) {
            self.parse_core_wasm_section(payload?)?
        }
        Ok(())
    }

    fn parse_core_wasm_section(&mut self, payload: Payload<'wasm>) -> Result<()> {
        match payload {
            Payload::Version { num, encoding, .. } => match encoding {
                Encoding::Module => eprintln!("> WebAswembly core module version {}", num),
                Encoding::Component => bail!("Unexpected WebAssembly component version {}", num),
            },
            Payload::TypeSection(tys) => {
                eprintln!("Type section:");
                let mut encoding_types = wasm_encoder::TypeSection::new();
                for ty in tys {
                    let ty = ty?;
                    match ty {
                        wasmparser::Type::Func(fty) => {
                            let mut params = vec![];
                            eprint!("  (func");
                            if !fty.params().is_empty() {
                                eprint!(" (param");
                                for p in fty.params() {
                                    eprint!(" {:?}", p.to_string().to_ascii_lowercase());
                                    params.push(map_val_type(*p))
                                }
                                eprint!(")");
                            }
                            let mut results = vec![];
                            if !fty.results().is_empty() {
                                eprint!(" (result");
                                for r in fty.results() {
                                    eprint!(" {}", r.to_string().to_ascii_lowercase());
                                    results.push(map_val_type(*r))
                                }
                                eprint!(")");
                            }
                            eprintln!(")");
                            self.llvm.types.push(fty);
                            encoding_types.function(params, results);
                        }
                        wasmparser::Type::Array(aty) => todo!("unimplemented phase 3 proposal: GC"),
                    }
                }
                self.encoding.section(&encoding_types);
            }
            Payload::ImportSection(imports) => {
                eprintln!("Import section:");
                let mut encoding_imports = wasm_encoder::ImportSection::new();
                for import in imports {
                    let import = import?;
                    let encoding_import = match import.ty {
                        TypeRef::Func(idx) => {
                            eprintln!(
                                "  (import \"{}\" \"{}\" (func (;{};) (type {})))",
                                import.module, import.name, self.func_count, idx
                            );
                            self.llvm.create_import_function(
                                idx as usize,
                                import.module,
                                import.name,
                            )?;
                            self.func_count += 1;
                            wasm_encoder::EntityType::Function(idx)
                        }
                        TypeRef::Memory(memory) => {
                            eprint!(
                                "  (import \"{}\" \"{}\" (memory (;0;) {}",
                                import.module, import.name, memory.initial
                            );
                            if let Some(max) = memory.maximum {
                                eprint!(" {}", max)
                            }
                            if memory.shared {
                                eprint!(" shared")
                            }
                            eprintln!("))");
                            self.llvm.create_memory(memory, true)?;
                            wasm_encoder::EntityType::Memory(wasm_encoder::MemoryType {
                                minimum: memory.initial,
                                maximum: memory.maximum,
                                memory64: memory.memory64,
                                shared: memory.shared,
                            })
                        }
                        TypeRef::Global(global) => {
                            eprintln!(
                                "  (import \"{}\" \"{}\" (global (;{};) (mut {}))",
                                import.module,
                                import.name,
                                self.global_count,
                                global.content_type.to_string().to_ascii_lowercase()
                            );
                            self.llvm.create_import_global(&global)?;
                            self.global_count += 1;
                            wasm_encoder::EntityType::Global(wasm_encoder::GlobalType {
                                val_type: map_val_type(global.content_type),
                                mutable: global.mutable,
                            })
                        }
                        TypeRef::Table(table) => {
                            eprint!(
                                "  (import \"{}\" \"{}\" (table (;{};) {}",
                                import.module, import.name, self.table_count, table.initial
                            );
                            if let Some(max) = table.maximum {
                                eprint!(" {}", max)
                            }
                            eprintln!(" funcref))");
                            self.llvm.create_import_table(&table)?;
                            self.table_count += 1;
                            wasm_encoder::EntityType::Table(wasm_encoder::TableType {
                                element_type: map_ref_type(table.element_type),
                                minimum: table.initial,
                                maximum: table.maximum,
                            })
                        }
                        _ => todo!("unimplemented import type: Tag"), // TODO: tag
                    };
                    encoding_imports.import(import.module, import.name, encoding_import);
                }
                self.encoding.section(&encoding_imports);
            }
            Payload::FunctionSection(funcs) => {
                let mut encoding_funcs = wasm_encoder::FunctionSection::new();
                for func in funcs {
                    let func = func?;
                    self.llvm.create_next_function(func)?;
                    encoding_funcs.function(func);
                }
                self.encoding.section(&encoding_funcs);
                eprintln!("Function section parsed");
            }
            Payload::TableSection(tables) => {
                eprintln!("Table section:");
                let mut encoding_tables = wasm_encoder::TableSection::new();
                for table in tables {
                    let table = table?;
                    eprintln!("  table: {:?}", table);
                    eprint!("  (table (;{};) {}", self.table_count, table.ty.initial);
                    if let Some(max) = table.ty.maximum {
                        eprint!(" {}", max)
                    }
                    eprintln!(" funcref)");
                    self.llvm.create_table(&table)?;
                    self.table_count += 1;
                    if let TableInit::Expr(constexpr) = table.init {
                        encoding_tables.table_with_init(
                            wasm_encoder::TableType {
                                element_type: map_ref_type(table.ty.element_type),
                                minimum: table.ty.initial,
                                maximum: table.ty.maximum,
                            },
                            &map_const_expr(constexpr),
                        );
                    } else {
                        encoding_tables.table(wasm_encoder::TableType {
                            element_type: map_ref_type(table.ty.element_type),
                            minimum: table.ty.initial,
                            maximum: table.ty.maximum,
                        });
                    }
                }
                self.encoding.section(&encoding_tables);
            }
            Payload::MemorySection(memories) => {
                eprintln!("Memory section:");
                let mut encoding_memory = wasm_encoder::MemorySection::new();
                for mem in memories {
                    let mem = mem?;
                    eprintln!("  memory: {:?}", mem);
                    self.llvm.create_memory(mem, false)?;
                    encoding_memory.memory(wasm_encoder::MemoryType {
                        minimum: mem.initial,
                        maximum: mem.maximum,
                        memory64: mem.memory64,
                        shared: mem.shared,
                    });
                }
                self.encoding.section(&encoding_memory);
            }
            Payload::TagSection(_) => {
                todo!("WebAssembly Tag is not supported")
            }
            Payload::GlobalSection(globals) => {
                eprintln!("Global section:");
                let mut encoding_global = wasm_encoder::GlobalSection::new();
                for global in globals {
                    let global = global?;
                    eprintln!("  global: {:?}", global);
                    self.llvm.create_global(&global)?;
                    self.global_count += 1;
                    encoding_global.global(
                        wasm_encoder::GlobalType {
                            val_type: map_val_type(global.ty.content_type),
                            mutable: global.ty.mutable,
                        },
                        &map_const_expr(global.init_expr),
                    );
                }
                self.encoding.section(&encoding_global);
            }
            Payload::ExportSection(exports) => {
                eprintln!("Export section:");
                let mut encoding_export = wasm_encoder::ExportSection::new();
                for export in exports {
                    let export = export?;
                    eprintln!("  export: {:?}", export);
                    self.llvm.setup_export(&export)?;
                    encoding_export.export(export.name, map_export_type(export.kind), export.index);
                }
                self.encoding.section(&encoding_export);
            }
            Payload::StartSection { func, .. } => {
                eprintln!("Start section:");
                eprintln!("  start function: {}", func);
                self.encoding.section(&wasm_encoder::StartSection {
                    function_index: func,
                });
            }
            Payload::ElementSection(elems) => {
                eprintln!("Element section:");
                let mut encoding_elements = wasm_encoder::ElementSection::new();
                for elem in elems {
                    let elem = elem?;
                    eprintln!("  elem: {:?} {:?}", elem.ty, elem.range);
                    let encoding_const_expr: wasm_encoder::ConstExpr;
                    let encoding_funcs: Vec<u32>;
                    let mut encoding_exprs: Vec<wasm_encoder::ConstExpr>;
                    encoding_elements.segment(wasm_encoder::ElementSegment {
                        mode: match elem.kind {
                            wasmparser::ElementKind::Active {
                                table_index,
                                offset_expr,
                            } => {
                                encoding_const_expr = map_const_expr(offset_expr);
                                wasm_encoder::ElementMode::Active {
                                    table: table_index,
                                    offset: &encoding_const_expr,
                                }
                            }
                            wasmparser::ElementKind::Declared => {
                                wasm_encoder::ElementMode::Declared
                            }
                            wasmparser::ElementKind::Passive => wasm_encoder::ElementMode::Passive,
                        },
                        elements: match elem.items {
                            wasmparser::ElementItems::Functions(funcs) => {
                                encoding_funcs = funcs.into_iter().try_collect()?;
                                wasm_encoder::Elements::Functions(&encoding_funcs)
                            }
                            wasmparser::ElementItems::Expressions(exprs) => {
                                encoding_exprs = vec![];
                                for e in exprs {
                                    encoding_exprs.push(map_const_expr(e?))
                                }
                                wasm_encoder::Elements::Expressions(
                                    map_ref_type(elem.ty),
                                    &encoding_exprs,
                                )
                            }
                        },
                    });
                }
                self.encoding.section(&encoding_elements);
            }
            Payload::DataCountSection { count, .. } => {
                eprintln!("Number of data sections: {count}");
            }
            Payload::CodeSectionStart { count, size, .. } => {
                eprintln!("Number of function: {count}");
                eprintln!("Size of code section: {size}");
                self.llvm.finish_store_setup()?;
            }
            Payload::CodeSectionEntry(code) => {
                let locals = code.get_locals_reader()?;
                let ops = code.get_operators_reader()?;
                self.llvm.compile_function(locals, ops)?;
                eprintln!("CodeSection parsed: func{}", self.func_count);
                self.func_count += 1;
            }
            Payload::DataSection(datas) => {
                eprintln!("Data section:");
                let mut encoding_datas = wasm_encoder::DataSection::new();
                for data in datas {
                    let data = data?;
                    eprint!("{}B ", data.data.len());
                    let constexpr;
                    encoding_datas.segment(wasm_encoder::DataSegment {
                        mode: match data.kind {
                            wasmparser::DataKind::Active {
                                memory_index,
                                offset_expr,
                            } => {
                                constexpr = map_const_expr(offset_expr);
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
                self.encoding.section(&encoding_datas);
                eprintln!("DataSection parsed")
            }
            Payload::CustomSection(custom) => {
                let name = custom.name();
                eprint!("CustomSection: {}", name);
                if name.starts_with(".debug_") {
                    eprintln!(" ignored") // convert to ELF dwarf?
                } else if name == "producers" {
                    eprintln!(" ignored") // print it? check SDK?
                } else if name == "target_features" {
                    eprintln!(" ignored") // check feature not implemented
                } else {
                    eprintln!(" encoded");
                    self.encoding.section(&wasm_encoder::CustomSection {
                        name: custom.name().into(),
                        data: custom.data().into(),
                    });
                }
            }
            Payload::End(..) => {
                eprintln!("> Parsing WebAssembly core module completed")
            }
            p @ _ => todo!("unknown section: {:?}", p),
        }
        Ok(())
    }

    pub fn finish(self) -> (inkwell::module::Module<'wasm>, Vec<u8>) {
        let module = self.llvm.module;
        let encoded = self.encoding.finish();
        (module, encoded)
    }
}

fn map_val_type(parser: wasmparser::ValType) -> wasm_encoder::ValType {
    match parser {
        wasmparser::ValType::I32 => wasm_encoder::ValType::I32,
        wasmparser::ValType::I64 => wasm_encoder::ValType::I64,
        wasmparser::ValType::F32 => wasm_encoder::ValType::F32,
        wasmparser::ValType::F64 => wasm_encoder::ValType::F64,
        wasmparser::ValType::V128 => wasm_encoder::ValType::V128,
        wasmparser::ValType::Ref(r) => todo!("ref"),
    }
}

fn map_ref_type(parser: wasmparser::RefType) -> wasm_encoder::RefType {
    wasm_encoder::RefType {
        nullable: parser.is_nullable(),
        heap_type: match parser.heap_type() {
            wasmparser::HeapType::Indexed(i) => wasm_encoder::HeapType::Indexed(i),
            wasmparser::HeapType::Func => wasm_encoder::HeapType::Func,
            wasmparser::HeapType::Extern => wasm_encoder::HeapType::Extern,
            wasmparser::HeapType::Any => wasm_encoder::HeapType::Any,
            wasmparser::HeapType::None => wasm_encoder::HeapType::None,
            wasmparser::HeapType::NoExtern => wasm_encoder::HeapType::NoExtern,
            wasmparser::HeapType::NoFunc => wasm_encoder::HeapType::NoFunc,
            wasmparser::HeapType::Eq => wasm_encoder::HeapType::Eq,
            wasmparser::HeapType::Struct => wasm_encoder::HeapType::Struct,
            wasmparser::HeapType::Array => wasm_encoder::HeapType::Array,
            wasmparser::HeapType::I31 => wasm_encoder::HeapType::I31,
        },
    }
}

fn map_export_type(parser: wasmparser::ExternalKind) -> wasm_encoder::ExportKind {
    match parser {
        wasmparser::ExternalKind::Func => wasm_encoder::ExportKind::Func,
        wasmparser::ExternalKind::Global => wasm_encoder::ExportKind::Global,
        wasmparser::ExternalKind::Memory => wasm_encoder::ExportKind::Memory,
        wasmparser::ExternalKind::Table => wasm_encoder::ExportKind::Table,
        wasmparser::ExternalKind::Tag => wasm_encoder::ExportKind::Tag,
    }
}

fn map_const_expr<'a>(parser: wasmparser::ConstExpr<'a>) -> wasm_encoder::ConstExpr {
    let mut inst = parser.get_binary_reader();
    let inst = inst.read_bytes(inst.bytes_remaining()).unwrap();
    let mut inst = inst.to_owned();
    // Remove the tail end instruction
    // See impl Encode for ConstExpr
    inst.pop();
    wasm_encoder::ConstExpr::raw(inst)
}
