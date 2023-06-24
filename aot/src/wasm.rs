use std::collections::HashMap;

use color_eyre::{eyre::bail, Result};
use inkwell::context::Context as LLVMContext;
use wasmparser::{
    Data, Element, Encoding, Export, Global, MemoryType, Parser, Payload, Table, TypeRef,
};

use crate::ModuleContext;

pub struct ParserContext<'wasm> {
    llvm_ctx: &'wasm LLVMContext,
    parsing_core_wasm: Option<CoreWasmContext<'wasm>>,
    parsed_core_wasm: Vec<()>,
}

pub struct CoreWasmContext<'wasm> {
    module: ModuleContext<'wasm>,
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
        println!("{}", self.module.module.to_string());
        if let Err(e) = self.module.module.verify() {
            eprintln!("Error: {}", e.to_string())
        }
        Ok(())
    }

    fn parse_core_wasm_section(&mut self, payload: Payload<'wasm>) -> Result<()> {
        match payload {
            Payload::Version { num, encoding, .. } => match encoding {
                Encoding::Module => eprintln!("> WebAswembly core module version {}", num),
                Encoding::Component => panic!("WebAssembly component version {}", num),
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
                    let idx = match import.ty {
                        TypeRef::Func(idx) => idx,
                        _ => todo!("unimplemented import type"),
                    };
                    eprintln!(
                        "  (import \"{}\" \"{}\" (type {}))",
                        import.module, import.name, idx
                    );
                    let ty = self.module.types[idx as usize].clone();
                    let llvm_ty = self.module.map_func_ty_to_llvm(&ty);
                    let ptr = self.module.module.add_function(
                        &format!("{}.{}", import.module, import.name),
                        llvm_ty,
                        Some(inkwell::module::Linkage::External),
                    );
                    self.module.import_funcs.push(crate::ImportFunc {
                        module: import.module,
                        name: import.name,
                        ty,
                        ptr,
                    })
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
            }
            Payload::MemorySection(memories) => {
                eprintln!("Memory section:");
                for mem in memories.into_iter() {
                    let mem = mem?;
                    eprintln!("  memory: {:?}", mem);
                    if self.memories.len() >= 1 {
                        todo!("unimplemented phase 1 proposal: multi memory")
                    }
                    self.module.create_memory(mem)?;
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
                    self.elems.push(elem);
                }
            }
            Payload::DataCountSection { count, .. } => {
                eprintln!("Number of data sections: {count}");
            }
            Payload::CodeSectionStart { count, size, .. } => {
                eprintln!("Number of function: {count}");
                eprintln!("Size of code section: {size}")
            }
            Payload::CodeSectionEntry(code) => {
                let locals = code.get_locals_reader()?;
                let ops = code.get_operators_reader()?;
                self.module.compile_function(locals, ops)?;
                eprintln!("CodeSection parsed: func{}", self.module.import_funcs.len() + self.module.current - 1);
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
            core_ctx.parse_core_wasm_bytes(bytes)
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

#[test]
fn add() -> Result<()> {
    let llvm_ctx = LLVMContext::create();
    // let buf: Vec<u8> = std::fs::read("../tests/import-new/c-guest/c-guest.cwasm").unwrap();
    let buf: Vec<u8> = std::fs::read("../tests/coremark/coremark.wasm").unwrap();
    let mut ctx = ParserContext::new(&llvm_ctx);
    ctx.parse_wasm_bytes(&buf)
}
