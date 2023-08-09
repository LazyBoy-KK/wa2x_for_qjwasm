use wasmparser::{Encoding, ExternalKind, Operator, Payload};

use color_eyre::{
    eyre::{bail, ensure},
    Result,
};

use super::*;
use crate::*;

impl Metadata {
    /// parse metadata from wasm encoding binary, ignore code section
    pub(crate) fn parse_section(&mut self, payload: Payload<'static>) -> Result<()> {
        match payload {
            Payload::Version { num, encoding, .. } => match encoding {
                Encoding::Module => log::trace!("WebAssembly core module version {num}"),
                Encoding::Component => bail!("WebAssembly component version {num} is WIP"),
            },
            Payload::TypeSection(tys) => {
                for ty in tys {
                    match ty? {
                        wasmparser::Type::Func(fty) => self.func_types.push(fty),
                        wasmparser::Type::Array(_) => {
                            bail!("unimplemented phase 3 proposal: GC")
                        }
                    }
                }
            }
            Payload::ImportSection(imports) => {
                for import in imports {
                    let import = import?;
                    match import.ty {
                        wasmparser::TypeRef::Memory(memory) => {
                            ensure!(
                                self.offsets.memory.is_none(),
                                "multi-memory is not supported"
                            );
                            let vis = if memory.shared {
                                VMMemoryVisibility::Shared
                            } else {
                                VMMemoryVisibility::Import
                            };
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: 0,
                                ty: ExternalKind::Memory,
                            });
                            self.offsets.memory = Some(VMMemory {
                                memory_base: 0,
                                page_num: 0,
                                vis,
                                initial: memory.initial as u32,
                                maximum: memory.maximum.map(|m| m as u32),
                            });
                        }
                        wasmparser::TypeRef::Global(global) => {
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: self.offsets.globals.len() as u32,
                                ty: ExternalKind::Global,
                            });
                            self.offsets.globals.push(VMGlobal::Stored(VMStoredGlobal {
                                offset: 0,
                                ty: global.content_type,
                                indirect: global.mutable,
                                init: Val::zero(global.content_type),
                            }))
                        }
                        wasmparser::TypeRef::Func(idx) => {
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: self.offsets.import_funcs.len() as u32,
                                ty: ExternalKind::Func,
                            });
                            self.offsets.import_funcs.push(ImportFunc {
                                type_index: idx,
                                offset: 0,
                                addr: None,
                            });
                        }
                        wasmparser::TypeRef::Table(table) => {
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: self.offsets.tables.len() as u32,
                                ty: ExternalKind::Table,
                            });
                            self.offsets.tables.push(VMTable {
                                types: 0,
                                ptrs: 0,
                                len_pos: 0,
                                indirect: true,
                                initial: table.initial,
                                maximum: table.maximum,
                            })
                        }
                        wasmparser::TypeRef::Tag(_) => bail!("unimplemented import type: Tag"),
                    }
                    self.offsets.import_global_count = self.offsets.globals.len() as u32;
                    self.offsets.import_table_count = self.offsets.tables.len() as u32
                }
            }
            Payload::FunctionSection(funcs) => {
                for func in funcs {
                    let type_index = func?;
                    self.funcs.push(InternalFunc {
                        type_index,
                        addr: None,
                    })
                }
            }
            Payload::TableSection(tables) => {
                for table in tables {
                    let table = table?;
                    let indirect = table.ty.maximum != Some(table.ty.initial);
                    self.offsets.tables.push(VMTable {
                        types: 0,
                        ptrs: 0,
                        len_pos: 0,
                        indirect, // reset if export
                        initial: table.ty.initial,
                        maximum: table.ty.maximum,
                    });
                    if let wasmparser::TableInit::Expr(_) = table.init {
                        bail!("unimplemented stage 3 proposal: function-references")
                    }
                }
            }
            Payload::MemorySection(memories) => {
                for memory in memories {
                    let memory = memory?;
                    ensure!(
                        self.offsets.memory.is_none(),
                        "multi-memory is not supported"
                    );
                    ensure!(!memory.memory64, "memory64 is not supported");
                    let vis = if memory.shared {
                        VMMemoryVisibility::Shared
                    } else {
                        VMMemoryVisibility::Defined
                    };
                    self.offsets.memory = Some(VMMemory {
                        memory_base: 0,
                        page_num: 0,
                        vis,
                        initial: memory.initial as u32,
                        maximum: memory.maximum.map(|m| m as u32),
                    })
                }
            }
            Payload::GlobalSection(globals) => {
                for global in globals {
                    let global = global?;
                    let ty = global.ty.content_type;
                    let init = match global.init_expr.get_operators_reader().read()? {
                        Operator::I32Const { value } if ty == ValType::I32 => Val::I32(value),
                        Operator::I64Const { value } if ty == ValType::I64 => Val::I64(value),
                        Operator::F32Const { value } if ty == ValType::F32 => {
                            Val::F32(f32::from_bits(value.bits()))
                        }
                        Operator::F64Const { value } if ty == ValType::F64 => {
                            Val::F64(f64::from_bits(value.bits()))
                        }
                        Operator::V128Const { .. } if ty == ValType::V128 => {
                            todo!("v128")
                        }
                        Operator::RefNull { .. } => todo!("ref"),
                        Operator::RefFunc { .. } => todo!("ref"),
                        _ => bail!("Invalid const expression"),
                    };
                    let global = if global.ty.mutable {
                        VMGlobal::Stored(VMStoredGlobal {
                            offset: 0,
                            ty,
                            indirect: false,
                            init,
                        })
                    } else {
                        VMGlobal::Const(VMConstGlobal { val: init })
                    };
                    self.offsets.globals.push(global)
                }
            }
            Payload::ExportSection(exports) => {
                for export in exports {
                    let export = export?;
                    match export.kind {
                        ExternalKind::Table => {
                            self.offsets.tables[export.index as usize].indirect = true
                        }
                        ExternalKind::Global => {
                            if let VMGlobal::Stored(global) =
                                &mut self.offsets.globals[export.index as usize]
                            {
                                global.indirect = true;
                            }
                        }
                        _ => {}
                    }
                    self.exports.insert(
                        export.name,
                        ExportItem {
                            name: export.name,
                            index: export.index,
                            ty: export.kind,
                        },
                    );
                }
            }
            Payload::StartSection { func, .. } => {
                self.start_func = Some(func);
            }
            Payload::ElementSection(elems) => {
                for elem in elems {
                    let elem = elem?;
                    ensure!(elem.ty.is_func_ref(), "Only func ref is supported");
                    let kind = match elem.kind {
                        wasmparser::ElementKind::Active {
                            table_index,
                            offset_expr,
                        } => {
                            let table_index = table_index.unwrap_or(0);
                            let offset = match offset_expr.get_operators_reader().read()? {
                                Operator::I32Const { value } => Offset::Const(value as u32),
                                Operator::GlobalGet { global_index } => {
                                    // type is checked in validation
                                    Offset::Global(global_index)
                                }
                                _ => bail!("Invalid const expression"),
                            };
                            ElementKind::Active {
                                index: table_index,
                                offset,
                            }
                        }
                        // need by ref.func
                        wasmparser::ElementKind::Declared => ElementKind::Declared,
                        // need by table.init
                        wasmparser::ElementKind::Passive => ElementKind::Passive,
                    };
                    let items = match elem.items {
                        wasmparser::ElementItems::Functions(items) => {
                            items.into_iter().try_collect()?
                        }
                        wasmparser::ElementItems::Expressions(exprs) => {
                            let mut items = vec![];
                            for expr in exprs {
                                match expr?.get_operators_reader().read()? {
                                    Operator::RefFunc { function_index } => {
                                        items.push(function_index)
                                    }
                                    Operator::RefNull { .. } => items.push(u32::MAX),
                                    _ => bail!("Invalid const expression"),
                                }
                            }
                            items
                        }
                    };
                    self.elems.push(ElementItem { kind, items })
                }
            }
            Payload::DataSection(datas) => {
                for data in datas {
                    let data = data?;
                    let kind = match data.kind {
                        wasmparser::DataKind::Active {
                            memory_index,
                            offset_expr,
                        } => {
                            ensure!(memory_index == 0, "multi-memory is not supported");
                            let offset = match offset_expr.get_operators_reader().read()? {
                                Operator::I32Const { value } => Offset::Const(value as u32),
                                Operator::GlobalGet { global_index } => {
                                    // type is checked in validation
                                    Offset::Global(global_index)
                                }
                                _ => bail!("Invalid const expression"),
                            };
                            DataKind::Active { offset }
                        }
                        wasmparser::DataKind::Passive => DataKind::Passive,
                    };
                    self.datas.push(DataItem {
                        kind,
                        data: data.data,
                    })
                }
            }
            Payload::CustomSection(custom) => self.customs.push(CustomSection {
                name: custom.name(),
                data: custom.data(),
            }),
            _ => {}
        }
        Ok(())
    }
}
