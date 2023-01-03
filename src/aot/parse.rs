use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::num::NonZeroUsize;

use super::*;

use snafu::OptionExt;

impl AOTTargetInfo {
    pub fn check(&self) -> Result<()> {
        let aot_is_little_endian = self.bin_type & 1 == 0;
        let runtime_is_little_endian = if cfg!(target_endian = "little") {
            true
        } else if cfg!(target_endian = "big") {
            false
        } else {
            unreachable!("unknown endian")
        };
        check!(
            aot_is_little_endian == runtime_is_little_endian,
            InvalidTargetSnafu {
                msg: "endian is wrong"
            }
        );

        let aot_is_64_bit = self.bin_type & 2 != 0;
        let runtime_is_64_bit = if cfg!(target_pointer_width = "64") {
            true
        } else if cfg!(target_pointer_width = "32") {
            false
        } else {
            unreachable!("unsupported target_pointer_width")
        };

        check!(
            aot_is_64_bit == runtime_is_64_bit,
            InvalidTargetSnafu {
                msg: "pointer width is wrong"
            }
        );

        check!(
            self.e_type == ExecutableType::Relocatable as _
                || self.e_type == ExecutableType::XIP as _,
            InvalidTargetSnafu {
                msg: "invalid object file type"
            }
        );

        check!(
            self.e_version == E_VERSION_CURRENT,
            InvalidTargetSnafu {
                msg: "invalid elf file version"
            }
        );

        let target_str = if cfg!(target_arch = "x86") {
            "i386"
        } else if cfg!(target_arch = "x86_64") {
            "x86_64"
        } else if cfg!(target_arch = "xtensa") {
            "xtensa"
        } else if cfg!(target_arch = "arm") {
            //FIXME: thumb?
            "armv7"
        } else if cfg!(target_arch = "aarch64") {
            "aarch64v8"
        } else if cfg!(target_arch = "riscv") {
            "riscv"
        } else {
            unreachable!("unsupported target_arch")
        };

        check!(
            &self.arch[0..target_str.len()] == target_str.as_bytes(),
            InvalidTargetSnafu {
                msg: "invalid target type"
            }
        );

        Ok(())
    }
}

impl WasmType {
    fn from_code(code: u8) -> Option<Self> {
        use WasmType::*;
        match code {
            c if c == I32 as _ => Some(I32),
            c if c == I64 as _ => Some(I64),
            c if c == F32 as _ => Some(F32),
            c if c == F64 as _ => Some(F64),
            c if c == V128 as _ => Some(V128),
            c if c == FuncRef as _ => Some(FuncRef),
            c if c == ExternRef as _ => Some(ExternRef),
            _ => None,
        }
    }
    fn size(&self) -> usize {
        use WasmType::*;
        match self {
            I32 | F32 | FuncRef | ExternRef => size_of::<u32>(),
            I64 | F64 => size_of::<u64>(),
            V128 => 16,
            Void => 0,
        }
    }
}

impl AOTConstInstr {
    fn from_op_u64(op: u32, val: u64) -> Option<Self> {
        match op {
            op if op == OpCode::GetGlobal as _ => Some(AOTConstInstr::GlobalGet(val as _)),
            op if op == OpCode::I32Const as _ => {
                Some(AOTConstInstr::Const(WasmValue::I32(val as _)))
            }
            op if op == OpCode::I64Const as _ => {
                Some(AOTConstInstr::Const(WasmValue::I64(val as _)))
            }
            op if op == OpCode::F32Const as _ => Some(AOTConstInstr::Const(WasmValue::F32(
                f32::from_bits(val as u32),
            ))),
            op if op == OpCode::F64Const as _ => {
                Some(AOTConstInstr::Const(WasmValue::F64(f64::from_bits(val))))
            }
            op if op == OpCode::RefNull as _ => {
                Some(AOTConstInstr::Const(WasmValue::FuncRef(RefValue::null())))
            }
            op if op == OpCode::FuncRef as _ => {
                Some(AOTConstInstr::Const(WasmValue::FuncRef(RefValue(val as _))))
            }
            op if op == OpCode::V128Const as _ => {
                Some(AOTConstInstr::Const(WasmValue::V128(Box::new([val, 0]))))
            }
            _ => None,
        }
    }
    fn v128_add_hi(mut self, hi: u64) -> Option<Self> {
        if let AOTConstInstr::Const(WasmValue::V128(arr)) = &mut self {
            arr[1] = hi;
            Some(self)
        } else {
            None
        }
    }
}

impl AOTModule {
    pub fn load_module<R: AOTRead>(p: &mut PAL<R>) -> Result<AOTModule> {
        let magic_number = p.read::<u32>()?;
        check!(
            magic_number == AOT_MAGIC_NUMBER,
            InvalidFormatSnafu {
                msg: "magic header not detected",
                pos: p.pos()
            }
        );
        let version = p.read::<u32>()?;
        check!(
            version == AOT_CURRENT_VERSION,
            InvalidFormatSnafu {
                msg: "unknown binary version",
                pos: p.pos()
            }
        );
        let mut section_count = 0;
        let mut module = AOTModule::default();
        while !p.is_empty()? {
            let section_type = p.read::<u32>()?;
            let section_size = p.read::<u32>()? as usize;
            match section_type {
                i if i == AOTSectionType::TargetInfo as u32 => {
                    module.load_target_info_section(p, section_size)?;
                }
                i if i == AOTSectionType::InitData as u32 => {
                    module.load_init_data_section(p, section_size)?;
                }
                i if i == AOTSectionType::Text as u32 => {
                    module.load_text_section(p, section_size)?;
                }
                i if i == AOTSectionType::Function as u32 => {
                    module.load_function_section(p, section_size)?;
                }
                i if i == AOTSectionType::Export as u32 => {
                    module.load_export_section(p, section_size)?;
                }
                i if i == AOTSectionType::Relocation as u32 => {
                    module.load_relocation_section(p, section_size)?;
                }
                i if i == AOTSectionType::Custom as u32 => {
                    module.load_custom_section(p, section_size)?;
                }
                _ => {
                    return Err(Error::InvalidSection {
                        section_type,
                        msg: "Unkonwn section",
                        pos: p.pos(),
                    })
                }
            }
            p.align::<u32>()?;
            check!(
                section_type as usize == section_count
                    || section_type == AOTSectionType::Custom as u32
                        && section_count == (AOTSectionType::Relocation as usize + 1),
                InvalidSectionSnafu {
                    section_type,
                    msg: "unsorted section",
                    pos: p.pos()
                }
            );
            if section_type != AOTSectionType::Custom as u32 {
                section_count += 1;
            }
        }
        check!(
            section_count >= AOTSectionType::Relocation as usize + 1,
            InvalidFormatSnafu {
                msg: "missing section",
                pos: p.pos()
            }
        );
        Ok(module)
    }

    fn load_target_info_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let current_pos = obj.pos();
        self.target_info.bin_type = obj.read::<u16>()?;
        self.target_info.abi_type = obj.read::<u16>()?;
        self.target_info.e_type = obj.read::<u16>()?;
        self.target_info.e_machine = obj.read::<u16>()?;
        self.target_info.e_version = obj.read::<u32>()?;
        self.target_info.e_flags = obj.read::<u32>()?;
        let _reserved = obj.read::<u32>()?;
        for i in 0..16 {
            let bytes = obj.read()?;
            self.target_info.arch[i] = bytes;
        }
        check!(
            current_pos + len == obj.pos(),
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::TargetInfo,
                pos: current_pos,
                msg: "Invalid length of section",
            }
        );
        //self.target_info.check()
        Ok(())
    }

    fn load_init_data_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let current_pos = obj.pos();
        let import_memory_count = obj.read::<u32>()?;
        // FIXME: WAMR: We don't support import_memory_count > 0 currently
        check!(
            import_memory_count == 0,
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::InitData,
                msg: "read failed",
                pos: obj.pos(),
            }
        );

        let memory_count = obj.read::<u32>()?;
        self.memory.reserve_exact(memory_count as usize);
        for _ in 0..memory_count {
            let memory_flags = obj.read::<u32>()?;
            let num_bytes_per_page = obj.read::<u32>()?;
            println!("{}", num_bytes_per_page);
            check!(
                num_bytes_per_page as usize == super::WASM_PAGESIZE,
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    msg: "invalid page size",
                    pos: obj.pos(),
                }
            );
            let mem_init_page_count = obj.read::<u32>()?;
            let mem_max_page_count = obj.read::<u32>()?;
            self.memory.push(AOTMemory {
                memory_flags,
                mem_init_page_count,
                mem_max_page_count,
            });
        }

        let mem_init_data_count = obj.read::<u32>()?;
        self.init_data.reserve_exact(mem_init_data_count as usize);
        for _ in 0..mem_init_data_count {
            let is_passive_u32 = obj.read::<u32>()?;
            let memory_index = obj.read::<u32>()?;
            let init_expr_op = obj.read::<u32>()?;
            let init_expr_value = obj.read::<u64>()?;
            let offset =
                AOTConstInstr::from_op_u64(init_expr_op, init_expr_value).with_context(|| {
                    LoadSectionFailedSnafu {
                        section_type: AOTSectionType::InitData,
                        pos: obj.pos(),
                        msg: "Invalid op for init data",
                    }
                })?;
            let byte_count = obj.read::<u32>()?;
            let data = obj.read_exact(byte_count as usize)?;
            obj.align::<u32>()?;
            self.init_data.push(AOTMemInitData {
                is_passive: is_passive_u32 != 0,
                memory_index,
                offset,
                data,
            })
        }

        let import_table_count = obj.read::<u32>()?;
        self.import_table
            .reserve_exact(import_memory_count as usize);
        for _ in 0..import_table_count {
            let elem_type = obj.read::<u32>()?;
            let init_size = obj.read::<u32>()?;
            let max_size = obj.read::<u32>()?;
            let possible_grow_u32 = obj.read::<u32>()?;
            let possible_grow = (possible_grow_u32 & 0x1) != 0;
            check!(
                if !possible_grow {
                    init_size == max_size
                } else {
                    true
                },
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid import table, init_size != max_size"
                }
            );
            self.import_table.push(AOTImportTable {
                module: String::new(),
                name: String::new(),
                table: AOTTable {
                    elem_type,
                    table_flags: 0,
                    init_size,
                    max_size,
                    possible_grow,
                },
            });
            // FIXME:
            todo!("WAMR: module & name is not emited.");
        }

        let table_count = obj.read::<u32>()?;
        self.table.reserve_exact(import_memory_count as usize);
        for _ in 0..table_count {
            let elem_type = obj.read::<u32>()?;
            let table_flags = obj.read::<u32>()?;
            let init_size = obj.read::<u32>()?;
            let max_size = obj.read::<u32>()?;
            let possible_grow_u32 = obj.read::<u32>()?;
            let possible_grow = (possible_grow_u32 & 0x1) != 0;
            check!(
                if !possible_grow {
                    init_size == max_size
                } else {
                    true
                },
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid import table, init_size != max_size"
                }
            );
            self.table.push(AOTTable {
                elem_type,
                table_flags,
                init_size,
                max_size,
                possible_grow,
            });
        }

        let table_init_data_count = obj.read::<u32>()?;
        self.table_init_data
            .reserve_exact(table_init_data_count as usize);
        for _ in 0..table_init_data_count {
            let mode = obj.read::<u32>()?;
            let elem_type = obj.read::<u32>()?;
            let table_index = obj.read::<u32>()?;
            check!(
                (table_index as usize) < self.import_table.len() + self.table.len(),
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid index for element section",
                }
            );
            let init_expr_op = obj.read::<u32>()?;
            let init_expr_value = obj.read::<u64>()?;
            let offset =
                AOTConstInstr::from_op_u64(init_expr_op, init_expr_value).with_context(|| {
                    LoadSectionFailedSnafu {
                        section_type: AOTSectionType::InitData,
                        pos: obj.pos(),
                        msg: "Invalid opcode for element section's offset",
                    }
                })?;
            check!(
                match &offset {
                    AOTConstInstr::Const(i) => {
                        i.get_type() == WasmType::I32
                    }
                    _ => true,
                },
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid type for element section's offset",
                }
            );
            let func_index_count = obj.read::<u32>()?;
            let mut func_indexes = Vec::with_capacity(func_index_count as usize);
            for _ in 0..func_index_count {
                func_indexes.push(obj.read()?)
            }
            self.table_init_data.push(AOTTableInitData {
                mode,
                elem_type,
                is_dropped: false,
                table_index,
                offset,
                func_indexes,
            });
        }

        let func_type_count = obj.read::<u32>()?;
        self.func_type.reserve_exact(func_type_count as usize);
        for _ in 0..func_type_count {
            let param_count = obj.read::<u32>()?;
            let result_count = obj.read::<u32>()?;
            let raw_types = obj.read_exact(param_count as usize + result_count as usize)?;
            obj.align::<u32>()?;
            let mut param = Vec::with_capacity(param_count as _);
            let mut result = Vec::with_capacity(result_count as _);
            for &t in &raw_types[0..param_count as _] {
                param.push(
                    WasmType::from_code(t).with_context(|| LoadSectionFailedSnafu {
                        section_type: AOTSectionType::InitData,
                        pos: obj.pos(),
                        msg: "Invalid func type",
                    })?,
                );
            }
            for &t in &raw_types[result_count as _..] {
                result.push(
                    WasmType::from_code(t).with_context(|| LoadSectionFailedSnafu {
                        section_type: AOTSectionType::InitData,
                        pos: obj.pos(),
                        msg: "Invalid func type",
                    })?,
                );
            }
            let param_cell_num = param.iter().map(|t| t.size()).sum();
            let ret_cell_num = result.iter().map(|t| t.size()).sum();
            self.func_type.push(AOTFuncType {
                param,
                result,
                param_cell_num,
                ret_cell_num,
            })
        }

        let import_global_count = obj.read::<u32>()?;
        self.import_globals
            .reserve_exact(import_global_count as usize);
        let mut data_offset = 0;
        for _ in 0..import_global_count {
            let val_type_raw = obj.read::<u8>()?;
            let is_mutable_u8 = obj.read::<u8>()?;
            let module = obj.read_string()?;
            obj.align::<u16>()?;
            let name = obj.read_string()?;
            obj.align::<u16>()?;
            let val_type =
                WasmType::from_code(val_type_raw).with_context(|| LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid func type",
                })?;
            self.import_globals.push(AOTImportGlobal {
                module,
                name,
                val_type,
                is_mutable: is_mutable_u8 != 0,
                data_offset,
            });
            data_offset += val_type.size();
        }

        obj.align::<u32>()?;
        let global_count = obj.read::<u32>()?;
        self.globals.reserve_exact(global_count as usize);
        for _ in 0..global_count {
            let val_type_raw = obj.read::<u8>()?;
            let is_mutable_u8 = obj.read::<u8>()?;
            let init_expr_op = obj.read::<u16>()? as u32;
            let init_expr_value = obj.read::<u64>()?;
            let mut init_expr = AOTConstInstr::from_op_u64(init_expr_op, init_expr_value)
                .with_context(|| LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid op for init data",
                })?;
            if let AOTConstInstr::Const(WasmValue::V128(_)) = init_expr {
                let hi = obj.read()?;
                init_expr = init_expr.v128_add_hi(hi).unwrap();
            }
            let val_type =
                WasmType::from_code(val_type_raw).with_context(|| LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid func type",
                })?;
            self.globals.push(AOTGlobal {
                val_type,
                is_mutable: is_mutable_u8 != 0,
                init_expr,
                data_offset,
            });
            data_offset += val_type.size();
        }
        self.global_data_size = data_offset;

        let import_func_count = obj.read::<u32>()?;
        self.import_funcs.reserve_exact(import_func_count as usize);
        for _ in 0..import_func_count {
            let func_type_index = obj.read::<u16>()? as u32;
            check!(
                func_type_index < func_type_count,
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::InitData,
                    pos: obj.pos(),
                    msg: "Invalid func type index",
                }
            );
            let module = obj.read_string()?;
            obj.align::<u16>()?;
            let name = obj.read_string()?;
            obj.align::<u16>()?;
            self.import_funcs.push(AOTImportFunc {
                module,
                name,
                func_type_index,
            })
        }

        obj.align::<u32>()?;
        self.func_count = obj.read::<u32>()?;
        self.start_func_index = obj.read::<u32>()?;

        check!(
            self.start_func_index == u32::MAX
                || (self.start_func_index <= import_func_count + self.func_count),
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::InitData,
                pos: obj.pos(),
                msg: "invalid start_func_index",
            }
        );
        obj.skip(size_of::<u32>() * 7)?;

        let data_section_count = obj.read::<u32>()?;
        self.data_sections
            .reserve_exact(data_section_count as usize);
        for _ in 0..data_section_count {
            obj.align::<u16>()?;
            let name = obj.read_string()?;
            obj.align::<u32>()?;
            let len = obj.read::<u32>()?;
            let len = NonZeroUsize::new(len as usize).with_context(|| LoadSectionFailedSnafu {
                section_type: AOTSectionType::InitData,
                pos: obj.pos(),
                msg: "0 size section",
            })?;
            let data = obj.read_to_mmap(len, 0, false)?;
            self.data_sections.push(AOTObjectData { name, data })
        }

        check!(
            current_pos + len == obj.pos(),
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::InitData,
                pos: current_pos,
                msg: "Invalid length of section",
            }
        );
        Ok(())
    }

    fn load_text_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let literal_size = obj.read::<u32>()? as usize;
        //self.text.literal = obj.read_exact(literal_size)?;
        check!(
            literal_size == 0,
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::Text,
                pos: obj.pos(),
                msg: "unsupported text section"
            }
        );
        let code_size = len - literal_size - size_of::<u32>();
        let code_size =
            NonZeroUsize::new(code_size as usize).with_context(|| LoadSectionFailedSnafu {
                section_type: AOTSectionType::Text,
                pos: obj.pos(),
                msg: "0 size section",
            })?;
        self.text.code = obj.read_to_mmap(code_size, obj.plt_table_size(), true)?;
        self.init_plt_table(obj)?;
        Ok(())
    }

    fn init_plt_table<R: AOTRead>(&mut self, obj: &mut PAL<R>) -> Result<()> {
        let code_size = self.text.code.len();
        let plt_size = obj.plt_table_size();
        if code_size > 0 {
            let plt_table = &mut self.text.code[code_size - plt_size..];
            obj.init_plt_table(plt_table)?;
        }
        Ok(())
    }

    fn load_function_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let func_count = self.func_count as usize;
        check!(
            func_count * (size_of::<usize>() + size_of::<u32>()) == len,
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::Function,
                pos: obj.pos(),
                msg: "Invalid length of section",
            }
        );
        self.funcs.offset.reserve_exact(func_count);
        for _ in 0..func_count {
            let offset = obj.read::<usize>()?;
            check!(
                offset < self.text.code.len(),
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::Function,
                    pos: obj.pos(),
                    msg: "Invalid offset of function",
                }
            );
            self.funcs.offset.push(offset)
        }
        self.funcs.index.reserve_exact(func_count);
        for _ in 0..func_count {
            let index = obj.read::<u32>()?;
            check!(
                (index as usize) < self.func_type.len(),
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::Function,
                    pos: obj.pos(),
                    msg: "Invalid type of function",
                }
            );
            self.funcs.index.push(index);
        }
        Ok(())
    }

    fn load_export_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let current_pos = obj.pos();
        let export_count = obj.read::<u32>()?;
        self.export.reserve_exact(export_count as usize);
        for _ in 0..export_count {
            obj.align::<u32>()?;
            //TODO: check index
            let index = obj.read::<u32>()?;
            let kind = obj.read::<u8>()?;
            obj.skip(size_of::<u8>())?;
            let name = obj.read_string()?;
            self.export.push(AOTExport { name, kind, index });
        }
        check!(
            current_pos + len == obj.pos(),
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::Export,
                pos: current_pos,
                msg: "Invalid length of section",
            }
        );
        Ok(())
    }

    fn load_relocation_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let begin_pos = obj.pos();
        let symbol_count = obj.read::<u32>()?;
        let mut offsets = Vec::with_capacity(symbol_count as usize);
        for _ in 0..symbol_count {
            let offset = obj.read::<u32>()?;
            offsets.push(offset);
        }
        let total_string_len = obj.read::<u32>()? as usize;
        let symbol_pos = obj.pos();
        self.reloc.symbols.reserve_exact(symbol_count as usize);
        for i in 0..symbol_count as usize {
            check!(
                obj.pos() == symbol_pos + offsets[i] as usize,
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::Relocation,
                    pos: obj.pos(),
                    msg: "invalid offset of symbol strings"
                }
            );
            let symbol = obj.read_string()?;
            obj.align::<u16>()?;
            self.reloc.symbols.push(symbol);
        }
        check!(
            obj.pos() == symbol_pos + total_string_len,
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::Relocation,
                pos: obj.pos(),
                msg: "invalid length of symbol strings"
            }
        );
        obj.align::<u32>()?;
        let group_count = obj.read::<u32>()?;
        self.reloc.groups.reserve_exact(group_count as usize);
        for _ in 0..group_count {
            let name_index = obj.read::<u32>()?;
            check!(
                name_index < symbol_count,
                LoadSectionFailedSnafu {
                    section_type: AOTSectionType::Relocation,
                    pos: obj.pos(),
                    msg: "invalid index of symbol strings"
                }
            );
            let section_name = self.reloc.symbols[name_index as usize].as_str();
            let is_text = matches!(section_name, ".rel.text" | ".rela.text");

            let relocation_count = obj.read::<u32>()?;
            let mut relocations = Vec::with_capacity(relocation_count as usize);
            for _ in 0..relocation_count {
                let offset = obj.read::<usize>()?;
                let addend = obj.read::<isize>()?;
                let relocation_type = obj.read::<u32>()?;
                let index = obj.read::<u32>()?;
                check!(
                    index < symbol_count,
                    LoadSectionFailedSnafu {
                        section_type: AOTSectionType::Relocation,
                        pos: obj.pos(),
                        msg: "invalid index of symbol strings"
                    }
                );
                let reloc = AOTRelocation {
                    offset,
                    addend,
                    relocation_type,
                    index,
                };
                if is_text {
                    self.do_text_relocation(obj, &reloc)?;
                }
                relocations.push(reloc)
            }
            if !is_text {
                let addr = self.get_relocation_data_addr(name_index as _)?;
                for reloc in &relocations {
                    self.do_data_relocation(obj, reloc, addr)?;
                }
            }
            self.reloc.groups.push(AOTRelocationGroup {
                index: name_index,
                relocations,
            });
        }
        self.text.code.map_rx()?;
        for d in &mut self.data_sections {
            d.data.map_ro()?;
        }
        check!(
            begin_pos + len == obj.pos(),
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::Relocation,
                pos: begin_pos,
                msg: "Invalid length of section",
            }
        );
        Ok(())
    }

    fn do_text_relocation<R: AOTRead>(
        &mut self,
        obj: &mut PAL<R>,
        reloc: &AOTRelocation,
    ) -> Result<()> {
        let s = self.reloc.symbols[reloc.index as usize].as_str();
        let addr = if s.starts_with(AOT_FUNC_PREFIX) {
            check!(
                s.len() > AOT_FUNC_PREFIX.len(),
                RelocationSnafu {
                    msg: "index is missing in symbol name",
                    symbol: s.to_owned()
                }
            );
            let func_index: usize =
                str::parse(&s[AOT_FUNC_PREFIX.len()..]).map_err(|_| Error::RelocationError {
                    msg: "do_text_relocation failed",
                    symbol: s.to_owned(),
                })?;
            check!(
                func_index < self.funcs.offset.len(),
                RelocationSnafu {
                    msg: "index is invalid in symbol name",
                    symbol: s.to_owned()
                }
            );
            RelocTargetAddr::AotSym(self.text.code[self.funcs.offset[func_index]..].as_ptr() as _)
        } else if s == ".text" {
            RelocTargetAddr::AotSym(self.text.code.as_ptr() as _)
        } else if s == ".data"
            || s == ".sdata"
            || s == ".rdata"
            || s == ".rodata"
            || s.starts_with(".rodata.cst")
            || s.starts_with(".rodata.str")
        {
            if let Some(data) = self.data_sections.iter().find(|d| d.name.as_str() == s) {
                RelocTargetAddr::AotSym(data.data.as_ptr() as _)
            } else {
                return Err(Error::RelocationError {
                    msg: "can't find symbol in aot object data",
                    symbol: s.to_owned(),
                });
            }
        } else {
            if let Some(idx) = obj.get_native_symbol_index(s) {
                RelocTargetAddr::NativeSym(idx)
            } else {
                return Err(Error::RelocationError {
                    msg: "can't find symbol in native symbols",
                    symbol: s.to_owned(),
                });
            }
        };
        println!(
            "code relocation: reloc {:x?} sym {}",
            reloc,
            s
        );
        obj.apply_relocation(&mut self.text.code, reloc, addr, s)
    }

    fn get_relocation_data_addr(&self, index: usize) -> Result<usize> {
        let symbol = self.reloc.symbols[index as usize].as_str();
        let data_section_name = if symbol.starts_with(".rela.") {
            &symbol[".rela".len()..]
        } else if symbol.starts_with(".rel.") {
            &symbol[".rel".len()..]
        } else if symbol.starts_with(".rdata") {
            symbol
        } else {
            return Err(Error::RelocationError {
                msg: "invalid symbol name in data relocation group",
                symbol: symbol.to_owned(),
            });
        };
        if let Some((idx, _)) = self
            .data_sections
            .iter()
            .enumerate()
            .find(|(_, d)| d.name.as_str() == data_section_name)
        {
            Ok(idx)
        } else {
            Err(Error::RelocationError {
                msg: "can't find data section in aot object data",
                symbol: data_section_name.to_owned(),
            })
        }
    }

    fn do_data_relocation<R: AOTRead>(
        &mut self,
        obj: &mut PAL<R>,
        reloc: &AOTRelocation,
        target: usize,
    ) -> Result<()> {
        check!(
            self.reloc.symbols[reloc.index as usize].as_str() == ".text",
            RelocationSnafu {
                msg: "invalid symbol name",
                symbol: self.reloc.symbols[reloc.index as usize].clone()
            }
        );
        let addr = RelocTargetAddr::AotSym(self.text.code.as_ptr() as _);
        println!(
            "data relocation: target section {} reloc {:x?} sym {}",
            self.data_sections[target].name,
            reloc,
            self.reloc.symbols[reloc.index as usize].as_str()
        );
        obj.apply_relocation(
            &mut self.data_sections[target].data,
            reloc,
            addr,
            self.reloc.symbols[reloc.index as usize].as_str(),
        )
    }

    fn load_custom_section<R: AOTRead>(&mut self, obj: &mut PAL<R>, len: usize) -> Result<()> {
        let begin_pos = obj.pos();
        let sub_section_type = obj.read::<u32>()?;
        return Ok(());
        match sub_section_type {
            t if t == AOTCustomSectionType::NativeSymbol as u32 => {
                todo!()
            }
            t if t == AOTCustomSectionType::Name as u32 => {
                let name_len = obj.read::<u32>()?;
                let name_buf = obj.read_exact(name_len as usize)?;
                let name = String::from_utf8(name_buf).with_context(|_| UTF8Snafu {
                    len,
                    pos: obj.pos(),
                })?;
                check!(
                    name == "name",
                    LoadSectionFailedSnafu {
                        section_type: AOTSectionType::Custom,
                        pos: obj.pos(),
                        msg: "name of custom section is `name`"
                    }
                );
                let name_type = obj.read::<u32>()?;
                //FIXME:
                check!(
                    name_type == 1,
                    LoadSectionFailedSnafu {
                        section_type: AOTSectionType::Custom,
                        pos: obj.pos(),
                        msg: "type of custom section's subsection is func"
                    }
                );
                let subsection_size = obj.read::<u32>()? as usize;
                check!(
                    obj.pos() + subsection_size == begin_pos + len,
                    LoadSectionFailedSnafu {
                        section_type: AOTSectionType::Custom,
                        pos: begin_pos,
                        msg: "Invalid length of subsection",
                    }
                );
                todo!()
            }
            t if t == AOTCustomSectionType::Raw as u32 => {
                todo!()
            }
            _ => {
                return Err(Error::LoadSectionFailed {
                    section_type: AOTSectionType::Custom,
                    pos: obj.pos(),
                    msg: "Unknown subsection",
                })
            }
        }
        check!(
            begin_pos + len == obj.pos(),
            LoadSectionFailedSnafu {
                section_type: AOTSectionType::Custom,
                pos: begin_pos,
                msg: "Invalid length of section",
            }
        );
        Ok(())
    }
}

#[test]
fn test2() {
    const HELLO: &'static str = "/home/han/Project/runtime/hello.amd64.aot";
    const ADD: &'static str = "/home/han/Project/runtime/add.amd64.aot";
    const CORE: &'static str = "/home/han/Project/runtime/coremark.aot";
    const CORE_NOPIC: &'static str = "/home/han/Project/runtime/coremark.nopic.aot";

    let file = std::fs::File::open(CORE_NOPIC).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();

    for t in module.func_type {
        println!("func type {:?} -> {:?}", t.param, t.result);
    }

    for g in module.import_globals {
        println!(
            "import global {} {}, type: {:?}",
            g.module, g.name, g.val_type
        )
    }

    for g in module.globals {
        println!(
            "defined global, type {:?}, value {:?}",
            g.val_type, g.init_expr
        );
    }

    for t in module.table {
        println!(
            "defined table, type {:x?}, size {}..{}, mut: {}",
            t.elem_type, t.init_size, t.max_size, t.possible_grow
        );
    }

    for t in module.table_init_data {
        println!(
            "defined element section type {} {:?}",
            t.elem_type, t.func_indexes
        )
    }

    for d in module.data_sections {
        println!("{}", d.name)
    }
    println!(
        ">{} {}",
        module.reloc.symbols.len(),
        module.reloc.groups.len()
    );
    for g in module.reloc.groups {
        println!(
            ">>{} {} {}",
            g.index,
            g.relocations.len(),
            module.reloc.symbols[g.index as usize]
        );
        /*for r in g.relocations {
            println!(
                ">>> {} {} {:x?} {}",
                r.index, r.addend, r.offset, r.relocation_type
            )
        }*/
    }
    println!("{:?}", module.reloc.symbols);
}
