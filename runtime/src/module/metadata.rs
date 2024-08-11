// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::vec;

use wasmparser::{Encoding, ExternalKind, Operator, Payload, RecGroup};

use super::*;
use crate::*;

impl Metadata {
    /// parse metadata from wasm encoding binary, ignore code section
    pub(crate) fn parse_section(
        &mut self,
        engine: &Engine,
        payload: Payload<'static>,
    ) -> Result<()> {
        match payload {
            Payload::Version { num, encoding, .. } => match encoding {
                Encoding::Module => {}
                Encoding::Component => panic!("WebAssembly component version {num} is WIP"),
            },
            Payload::TypeSection(tys) => {
                for ty in tys {
                    let ty = ty.context(BinarySnafu)?;
                    ensure!(!ty.is_explicit_rec_group(), WIPSnafu { proposal: "GC" });
                    let ty = ty.into_types().next().unwrap().composite_type;
                    let functy = match ty.inner {
                        wasmparser::CompositeInnerType::Func(ty) => ty,
                        _ => return Err(Box::new(Error::WIP { proposal: "GC" })),
                    };
                    self.func_types.push(functy)
                }
            }
            Payload::ImportSection(imports) => {
                #[cfg(any(feature = "jit", feature = "external_aot"))]
                let force_linkage = engine.config().force_linkage;
                #[cfg(not(any(feature = "jit", feature = "external_aot")))]
                let force_linkage = None;
                for import in imports {
                    let import = import.context(BinarySnafu)?;
                    match import.ty {
                        wasmparser::TypeRef::Memory(memory) => {
                            ensure!(
                                self.offsets.memory.is_none(),
                                WIPSnafu {
                                    proposal: "multi-memory"
                                }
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
                                maximum_offset: 0,
                                #[cfg(feature = "softmmu")]
                                softmmu: 0,
                                vis,
                                initial: memory.initial as u32,
                                maximum: if let Some(max) = memory.maximum {
                                    NonZeroU32::new(max as u32)
                                } else {
                                    None
                                },
                            });
                        }
                        wasmparser::TypeRef::Global(global) => {
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: self.offsets.globals.len() as u32,
                                ty: ExternalKind::Global,
                            });
                            self.offsets.globals.push(VMGlobal::Mut(VMStoredGlobal {
                                offset: 0,
                                ty: global.content_type,
                                indirect: global.mutable,
                                mutable: global.mutable,
                            }))
                        }
                        wasmparser::TypeRef::Func(idx) => {
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: self.offsets.import_funcs.len() as u32,
                                ty: ExternalKind::Func,
                            });
                            let linkage = if let Some(linkage) = force_linkage {
                                linkage
                            } else {
                                ImportFuncLinkage::from_module_name(import.module)
                            };
                            let import_func = ImportFunc {
                                type_index: idx,
                                offset: 0,
                                linkage,
                            };
                            self.offsets.import_funcs.push(import_func);
                        }
                        wasmparser::TypeRef::Table(table) => {
                            self.imports.push(ImportItem {
                                module: import.module,
                                name: import.name,
                                index: self.offsets.tables.len() as u32,
                                ty: ExternalKind::Table,
                            });
                            self.offsets.tables.push(VMTable {
                                index: 0,
                                len_ptr: 0,
                                indirect: true,
                                initial: table.initial as u32,
                                maximum: if let Some(max) = table.maximum {
                                    NonZeroU32::new(max as u32)
                                } else {
                                    None
                                },
                                ty: table.element_type,
                            })
                        }
                        wasmparser::TypeRef::Tag(_) => panic!("unimplemented import type: Tag"),
                    }
                    self.offsets.import_global_count = self.offsets.globals.len() as u32;
                    self.offsets.import_table_count = self.offsets.tables.len() as u32
                }
            }
            Payload::FunctionSection(funcs) => {
                for func in funcs {
                    let type_index = func.context(BinarySnafu)?;
                    self.funcs.push(InternalFunc {
                        type_index,
                        addr: NonNull::dangling(),
                    })
                }
            }
            Payload::TableSection(tables) => {
                for table in tables {
                    let table = table.context(BinarySnafu)?;
                    let indirect = table.ty.maximum != Some(table.ty.initial);
                    self.offsets.tables.push(VMTable {
                        index: 0,
                        len_ptr: 0,
                        indirect, // reset if export
                        initial: table.ty.initial as u32,
                        maximum: if let Some(max) = table.ty.maximum {
                            NonZeroU32::new(max as u32)
                        } else {
                            None
                        },
                        ty: table.ty.element_type,
                    });
                }
            }
            Payload::MemorySection(memories) => {
                for memory in memories {
                    let memory = memory.context(BinarySnafu)?;
                    ensure!(
                        self.offsets.memory.is_none(),
                        WIPSnafu {
                            proposal: "multi-memory"
                        }
                    );
                    ensure!(
                        !memory.memory64,
                        WIPSnafu {
                            proposal: "memory64"
                        }
                    );
                    let vis = if memory.shared {
                        VMMemoryVisibility::Shared
                    } else {
                        VMMemoryVisibility::Private
                    };
                    self.offsets.memory = Some(VMMemory {
                        memory_base: 0,
                        page_num: 0,
                        maximum_offset: 0,
                        #[cfg(feature = "softmmu")]
                        softmmu: 0,
                        vis,
                        initial: memory.initial as u32,
                        maximum: if let Some(max) = memory.maximum {
                            NonZeroU32::new(max as u32)
                        } else {
                            None
                        },
                    })
                }
            }
            Payload::GlobalSection(globals) => {
                for global in globals {
                    let global = global.context(BinarySnafu)?;
                    let ty = global.ty.content_type;
                    let global = if global.ty.mutable {
                        VMGlobal::Mut(VMStoredGlobal {
                            offset: 0,
                            ty,
                            indirect: false,
                            mutable: true,
                        })
                    } else {
                        let init = match global
                            .init_expr
                            .get_operators_reader()
                            .read()
                            .context(BinarySnafu)?
                        {
                            Operator::I32Const { value } if ty == ValType::I32 => Val::I32(value),
                            Operator::I64Const { value } if ty == ValType::I64 => Val::I64(value),
                            Operator::F32Const { value } if ty == ValType::F32 => {
                                Val::F32(f32::from_bits(value.bits()))
                            }
                            Operator::F64Const { value } if ty == ValType::F64 => {
                                Val::F64(f64::from_bits(value.bits()))
                            }
                            Operator::V128Const { value } if ty == ValType::V128 => {
                                Val::V128(V128::from_le_bytes(*value.bytes()))
                            }
                            Operator::RefNull { hty } => match hty {
                                HeapType::Abstract { shared, ty } => match ty {
                                    wasmparser::AbstractHeapType::Func => Val::FuncRef(None),
                                    wasmparser::AbstractHeapType::Extern => Val::ExternRef(None),
                                    _ => todo!("unsupportd heap type: {:?}", hty),
                                },
                                _ => todo!("unsupportd heap type: {:?}", hty),
                            },
                            // TODO: ref.func
                            Operator::RefFunc { .. } => todo!("ref"),
                            _ => {
                                self.offsets.globals.push(VMGlobal::Mut(VMStoredGlobal {
                                    offset: 0,
                                    ty,
                                    indirect: false,
                                    mutable: false,
                                }));
                                continue;
                            }
                        };
                        VMGlobal::Const(VMConstGlobal { val: init })
                    };
                    self.offsets.globals.push(global)
                }
            }
            Payload::ExportSection(exports) => {
                for export in exports {
                    let export = export.context(BinarySnafu)?;
                    match export.kind {
                        ExternalKind::Table => {
                            self.offsets.tables[export.index as usize].indirect = true
                        }
                        _ => {}
                    }
                    self.export2idx
                        .insert(export.name, self.exports.len() as u32);
                    self.exports.push(ExportItem {
                        name: export.name,
                        index: export.index,
                        ty: export.kind,
                    });
                }
            }
            Payload::StartSection { func, .. } => {
                self.start_func = Some(func);
            }
            Payload::ElementSection(elems) => {
                for elem in elems {
                    let elem = elem.context(BinarySnafu)?;
                    let kind = match elem.kind {
                        wasmparser::ElementKind::Active { .. } => ElementKind::Active,
                        // need by ref.func
                        wasmparser::ElementKind::Declared => ElementKind::Declared,
                        // need by table.init
                        wasmparser::ElementKind::Passive => ElementKind::Passive,
                    };
                    let (items, ty) = match elem.items {
                        wasmparser::ElementItems::Functions(items) => (
                            items.into_iter().try_collect().context(BinarySnafu)?,
                            RefType::FUNCREF,
                        ),
                        wasmparser::ElementItems::Expressions(ty, exprs) => {
                            let mut items = vec![];
                            for expr in exprs {
                                match expr
                                    .context(BinarySnafu)?
                                    .get_operators_reader()
                                    .read()
                                    .context(BinarySnafu)?
                                {
                                    Operator::RefFunc { function_index } => {
                                        items.push(function_index)
                                    }
                                    Operator::RefNull { .. } => items.push(u32::MAX),
                                    _ => return Error::invalid_const_expr(),
                                }
                            }
                            (items, ty)
                        }
                    };
                    self.elems.push(ElementItem { kind, items, ty })
                }
            }
            Payload::DataSection(datas) => {
                for data in datas {
                    let data = data.context(BinarySnafu)?;
                    let kind = match data.kind {
                        wasmparser::DataKind::Active { .. } => DataKind::Active,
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
