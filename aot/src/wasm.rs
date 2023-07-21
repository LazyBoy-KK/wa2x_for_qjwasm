/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

use std::collections::HashMap;

use color_eyre::{eyre::bail, Result};
use inkwell::context::Context as LLVMContext;
use wasmparser::{
    Data, Element, ElementItems, Encoding, Export, Global, MemoryType, Parser, Payload, Table,
    TypeRef,
};

use crate::ModuleContext;

pub struct ParserContext<'wasm> {
    llvm_ctx: &'wasm LLVMContext,
    pub parsing_core_wasm: Option<CoreWasmContext<'wasm>>,
    parsed_core_wasm: Vec<()>,
}

pub struct CoreWasmContext<'wasm> {
    pub module: ModuleContext<'wasm>,
    tables: Vec<Table<'wasm>>,
    memories: Vec<MemoryType>,
    globals: Vec<Global<'wasm>>,
    exports: Vec<Export<'wasm>>,
    start: Option<usize>,
    elems: Vec<Element<'wasm>>,
    datas: Vec<Data<'wasm>>,
    custom: HashMap<&'wasm str, &'wasm [u8]>,
}

impl<'wasm> CoreWasmContext<'wasm> {
    fn new(llvm_ctx: &'wasm LLVMContext, module_name: String) -> Self {
        Self {
            module: ModuleContext::new(llvm_ctx, module_name),
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: vec![],
            start: None,
            elems: vec![],
            datas: vec![],
            custom: HashMap::new(),
        }
    }

    fn parse_core_wasm_bytes(&mut self, bytes: &'wasm [u8]) -> Result<()> {
        for payload in Parser::new(0).parse_all(bytes) {
            self.parse_core_wasm_section(payload?)?
        }
        Ok(())
    }

    fn parse_core_wasm_section(&mut self, payload: Payload<'wasm>) -> Result<()> {
        match payload {
            Payload::Version { num, encoding, .. } => match encoding {
                Encoding::Module => eprintln!("> WebAswembly core module version {}", num),
                Encoding::Component => panic!("Unexpected WebAssembly component version {}", num),
            },
            Payload::TypeSection(tys) => {
                eprintln!("Type section:");
                for ty in tys.into_iter() {
                    let ty = ty?;
                    match ty {
                        wasmparser::Type::Func(fty) => {
                            eprint!("  (func");
                            if !fty.params().is_empty() {
                                eprint!(" (param");
                                for p in fty.params() {
                                    eprint!(" {:?}", p.to_string().to_ascii_lowercase())
                                }
                                eprint!(")");
                            }
                            if !fty.results().is_empty() {
                                eprint!(" (result");
                                for r in fty.results() {
                                    eprint!(" {}", r.to_string().to_ascii_lowercase())
                                }
                                eprint!(")");
                            }
                            eprintln!(")");
                            self.module.types.push(fty);
                        }
                        wasmparser::Type::Array(aty) => todo!("unimplemented phase 3 proposal: GC"),
                    }
                }
            }
            Payload::ImportSection(imports) => {
                eprintln!("Import section:");
                for import in imports.into_iter() {
                    let import = import?;
                    match import.ty {
                        TypeRef::Func(idx) => {
                            eprintln!(
                                "  (import \"{}\" \"{}\" (func (;{};) (type {})))",
                                import.module,
                                import.name,
                                self.module.store.import_funcs.len(),
                                idx
                            );
                            self.module.create_import_function(
                                idx as usize,
                                import.module,
                                import.name,
                            )?;
                        }
                        TypeRef::Memory(memory) => {
                            eprint!(
                                "  (import \"{}\" \"{}\" (memory (;0;) {}",
                                import.module, import.name, memory.initial
                            );
                            if let Some(max) = memory.maximum {
                                print!(" {}", max)
                            }
                            if memory.shared {
                                print!(" shared")
                            }
                            println!("))");
                            self.module.create_memory(memory, true)?;
                        }
                        TypeRef::Global(global) => {
                            eprintln!(
                                "  (import \"{}\" \"{}\" (global (;{};) (mut {}))",
                                import.module,
                                import.name,
                                self.module.store.globals.len(),
                                global.content_type.to_string().to_ascii_lowercase()
                            );
                            self.module.create_import_global(&global)?;
                        }
                        TypeRef::Table(table) => {
                            eprint!(
                                "  (import \"{}\" \"{}\" (table (;{};) {}",
                                import.module,
                                import.name,
                                self.module.store.tables.len(),
                                table.initial
                            );
                            if let Some(max) = table.maximum {
                                print!(" {}", max)
                            }
                            println!(" funcref");
                            self.module.create_import_table(&table)?;
                        }
                        _ => todo!("unimplemented import type: Tag"), // TODO: tag
                    };
                }
            }
            Payload::FunctionSection(funcs) => {
                for func in funcs.into_iter() {
                    let func = func? as usize;
                    let ty = self.module.types[func].clone();
                    self.module.create_next_function(ty)?;
                }
                eprintln!("Function section parsed");
            }
            Payload::TableSection(tables) => {
                eprintln!("Table section:");
                for table in tables.into_iter() {
                    let table = table?;
                    eprintln!("  table: {:?}", table);
                    self.tables.push(table);
                }
                self.module.create_tables(&self.tables)?;
            }
            Payload::MemorySection(memories) => {
                eprintln!("Memory section:");
                for mem in memories.into_iter() {
                    let mem = mem?;
                    eprintln!("  memory: {:?}", mem);
                    if self.memories.len() >= 1 {
                        todo!("unimplemented phase 1 proposal: multi memory")
                    }
                    self.module.create_memory(mem, false)?;
                    self.memories.push(mem);
                }
            }
            Payload::TagSection(_) => {
                todo!("WebAssembly Tag is not supported")
            }
            Payload::GlobalSection(globals) => {
                eprintln!("Global section:");
                for global in globals.into_iter() {
                    let global = global?;
                    eprintln!("  global: {:?}", global);
                    self.globals.push(global);
                }
                self.module.create_globals(&self.globals)?;
            }
            Payload::ExportSection(exports) => {
                eprintln!("Export section:");
                for export in exports.into_iter() {
                    let export = export?;
                    eprintln!("  export: {:?}", export);
                    self.module.setup_export(&export)?;
                    self.exports.push(export);
                }
            }
            Payload::StartSection { func, .. } => {
                eprintln!("Start section:");
                eprintln!("  start function: {}", func);
                self.start = Some(func as usize);
            }
            Payload::ElementSection(elems) => {
                eprintln!("Element section:");
                for elem in elems.into_iter() {
                    let elem = elem?;
                    eprintln!("  elem: {:?} {:?}", elem.ty, elem.range);
                    if let ElementItems::Functions(idx) = &elem.items {
                        // FIXME: allow export while don't allow to be preemptable
                        for i in idx.clone() {
                            self.module.funcs[(i? as usize) - self.module.store.import_funcs.len()]
                                .ptr
                                .set_linkage(inkwell::module::Linkage::External)
                        }
                    }
                    self.elems.push(elem);
                }
            }
            Payload::DataCountSection { count, .. } => {
                eprintln!("Number of data sections: {count}");
            }
            Payload::CodeSectionStart { count, size, .. } => {
                eprintln!("Number of function: {count}");
                eprintln!("Size of code section: {size}");
                self.module.finish_store_setup()?;
            }
            Payload::CodeSectionEntry(code) => {
                let locals = code.get_locals_reader()?;
                let ops = code.get_operators_reader()?;
                self.module.compile_function(locals, ops)?;
                eprintln!(
                    "CodeSection parsed: func{}",
                    self.module.store.import_funcs.len() + self.module.current - 1
                );
            }
            Payload::DataSection(datas) => {
                for data in datas.into_iter() {
                    self.datas.push(data?);
                }
                eprintln!("DataSection parsed")
            }
            Payload::CustomSection(custom) => {
                eprintln!("CustomSection: {}", custom.name());
                self.custom.insert(custom.name(), custom.data());
            }
            Payload::End(..) => {
                eprintln!("> Parsing WebAssembly core module completed")
            }
            p @ _ => todo!("unknown section: {:?}", p),
        }
        Ok(())
    }
}

impl<'wasm> ParserContext<'wasm> {
    pub fn new(llvm_ctx: &'wasm LLVMContext) -> Self {
        ParserContext {
            parsing_core_wasm: None,
            parsed_core_wasm: vec![],
            llvm_ctx,
        }
    }

    pub fn parse_wasm_bytes(&mut self, bytes: &'wasm [u8]) -> Result<()> {
        if Parser::is_component(bytes) {
            self.parse_component_bytes(bytes)
        } else if Parser::is_core_wasm(bytes) {
            let mut core_ctx = CoreWasmContext::new(&self.llvm_ctx, format!("module0"));
            core_ctx.parse_core_wasm_bytes(bytes)?;
            self.parsing_core_wasm = Some(core_ctx);
            Ok(())
        } else {
            bail!("invalid content")
        }
    }

    fn parse_component_bytes(&mut self, bytes: &'wasm [u8]) -> Result<()> {
        for payload in Parser::new(0).parse_all(&bytes) {
            if self.parsing_core_wasm.is_some() {
                let payload = payload?;
                if let Payload::End(..) = payload {
                    eprintln!("> Parsing WebAssembly core module completed")
                } else {
                    self.parsing_core_wasm
                        .as_mut()
                        .unwrap()
                        .parse_core_wasm_section(payload)?;
                }
            } else {
                match payload? {
                    Payload::Version { num, encoding, .. } => match encoding {
                        Encoding::Module => panic!("WebAswembly core module version {}", num),
                        Encoding::Component => eprintln!("WebAssembly component version {}", num),
                    },
                    Payload::ComponentTypeSection(i) => {
                        eprintln!("ComponentTypeSection")
                    }
                    Payload::ComponentImportSection(i) => {
                        eprintln!("ComponentImportSection")
                    }
                    Payload::ComponentAliasSection(i) => {
                        eprintln!("ComponentAliasSection")
                    }
                    Payload::InstanceSection(i) => {
                        eprintln!("InstanceSection")
                    }
                    Payload::ComponentCanonicalSection(i) => {
                        eprintln!("ComponentCanonicalSection")
                    }
                    Payload::CustomSection(i) => {
                        eprintln!("CustomSection")
                    }
                    Payload::ComponentExportSection(i) => {
                        eprintln!("CustomSection")
                    }
                    Payload::ModuleSection { .. } => {
                        self.parsing_core_wasm = Some(CoreWasmContext::new(
                            &self.llvm_ctx,
                            format!("module{}", self.parsed_core_wasm.len()),
                        ))
                    }
                    Payload::End(..) => {}
                    p @ _ => todo!("unknown section: {:?}", p),
                }
            }
        }
        Ok(())
    }
}
