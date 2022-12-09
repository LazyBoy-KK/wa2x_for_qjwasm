mod arch;
mod pal;
mod parse;

pub use arch::*;
pub use pal::*;
pub use parse::*;

use alloc::string::String;
use alloc::vec::Vec;
use core::{mem::size_of, result::Result as StdResult};

use snafu::prelude::*;

pub type Result<T> = StdResult<T, Error>;

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("Can't parse file, {msg}, pos: {pos}"))]
    InvalidFormat { pos: usize, msg: &'static str },
    #[snafu(display("Can't load aot file, {msg}"))]
    InvalidTarget { msg: &'static str },
    #[snafu(display("Unknown section {section_type}, {msg}, pos: {pos}"))]
    InvalidSection {
        section_type: u32,
        pos: usize,
        msg: &'static str,
    },
    #[snafu(display("Can't load section {section_type:?}, {msg}, pos: {pos}"))]
    LoadSectionFailed {
        section_type: AOTSectionType,
        pos: usize,
        msg: &'static str,
    },
    #[snafu(display("Can't parse bytes into utf-8, pos: {pos}, len: {len}"))]
    UTF8Error {
        pos: usize,
        len: usize,
        source: alloc::string::FromUtf8Error,
    },
    #[snafu(display("Can't do relocation on {symbol}"))]
    RelocationError { msg: &'static str, symbol: String },
    #[cfg(any(unix, windows))]
    IOError { source: std::io::Error },
}

// ====== Type define from WAMR ======
const AOT_MAGIC_NUMBER: u32 = u32::from_le_bytes([b'\0', b'a', b'o', b't']);
const AOT_CURRENT_VERSION: u32 = 3;
const E_VERSION_CURRENT: u32 = 1;
const AOT_FUNC_PREFIX: &'static str = "aot_func#";

#[derive(Debug)]
#[repr(u8)]
pub enum OpCode {
    GetGlobal = 0x23,
    I32Const = 0x41,
    I64Const = 0x42,
    F32Const = 0x43,
    F64Const = 0x44,
    RefNullConst = 0xD0,
    FuncRefConst = 0xD2,
    V128Const = 0xFD,
}

#[derive(Debug)]
pub enum AOTSectionType {
    TargetInfo = 0,
    InitData = 1,
    Text = 2,
    Function = 3,
    Export = 4,
    Relocation = 5,
    Custom = 100,
}

#[derive(Debug)]
enum ExecutableType {
    _None = 0,
    Relocatable = 1,
    _Executable = 2,
    _Dynamic = 3,
    XIP = 4,
}

#[derive(Debug, Default)]
pub struct AOTModule
{
    target_info: AOTTargetInfo,
    imported_memory: Vec<AOTImportMemory>,
    memory: Vec<AOTMemory>,
    init_data: Vec<AOTMemInitData>,
    import_table: Vec<AOTImportTable>,
    table: Vec<AOTTable>,
    table_init_data: Vec<AOTTableInitData>,
    func_type: Vec<AOTFuncType>,
    import_globals: Vec<AOTImportGlobal>,
    globals: Vec<AOTGlobal>,
    import_funcs: Vec<AOTImportFunc>,
    data_sections: Vec<AOTObjectData>,
    func_count: u32,
    start_func_index: u32,
    aux_data_end_global_index: u32,
    aux_data_end: u32,
    aux_heap_base_global_index: u32,
    aux_heap_base: u32,
    aux_stack_top_global_index: u32,
    aux_stack_bottom: u32,
    aux_stack_size: u32,
    text: AOTTextSection,
    funcs: AOTFunctionSection,
    export: Vec<AOTExport>,
    reloc: AOTRelocationSection,
}

#[derive(Debug, Default)]
struct AOTTargetInfo {
    bin_type: u16,
    abi_type: u16,
    e_type: u16,
    e_machine: u16,
    e_version: u32,
    e_flags: u32,
    arch: [u8; 16],
}

#[derive(Debug, Default)]
struct AOTImportMemory {
    module: String,
    name: String,
    memory: AOTMemory,
}

#[derive(Debug, Default)]
struct AOTMemory {
    memory_flags: u32,
    num_bytes_per_page: u32,
    mem_init_page_count: u32,
    mem_max_page_count: u32,
}

#[derive(Debug)]
struct AOTMemInitData {
    is_passive: bool,
    memory_index: u32,
    offset: AOTConstInstr,
    data: Vec<u8>,
}

#[derive(Debug)]
enum AOTConstInstr {
    GlobalGet(u32),
    I32Const(u32),
    I64Const(u64),
    V128Const(u128),
}

#[derive(Debug)]
struct AOTImportTable {
    module: String,
    name: String,
    table: AOTTable,
}

#[derive(Debug)]
struct AOTTable {
    elem_type: u32,
    table_flags: u32,
    table_init_size: u32,
    table_max_size: u32,
    possible_grow: bool,
}

#[derive(Debug)]
struct AOTTableInitData {
    mode: u32,
    elem_type: u32,
    is_dropped: bool,
    table_index: u32,
    offset: AOTConstInstr,
    func_indexes: Vec<u32>,
}

#[derive(Debug, Default)]
struct AOTFuncType {
    param: Vec<WasmType>,
    result: Vec<WasmType>,
    param_cell_num: usize,
    ret_cell_num: usize,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy)]
enum WasmType {
    I32 = 0x7F,
    I64 = 0x7E,
    F32 = 0x7D,
    F64 = 0x7C,
    V128 = 0x7B,
    FuncRef = 0x70,
    ExternRef = 0x6F,
    Void = 0x40,
}

#[derive(Debug)]
struct AOTImportGlobal {
    module: String,
    name: String,
    val_type: WasmType,
    is_mutable: bool,
    data_offset: usize,
}

// TODO: lookup AOTImportGlobal from WASI
// wasm_native_lookup_libc_builtin_global

#[derive(Debug)]
struct AOTGlobal {
    val_type: WasmType,
    is_mutable: bool,
    init_expr: AOTConstInstr,
    data_offset: usize,
}

#[derive(Debug)]
struct AOTImportFunc {
    module: String,
    name: String,
    func_type_index: u32,
    // FIXME: resolve native symbol
    //func_ptr_linked: *const u8,
    //signature: &'static str,
    //attachment: *const u8,
    //call_conv_raw: bool,
    //call_conv_wasm_c_api: bool,
    //wasm_c_api_with_env: bool
}

// TODO: resolve AOTImportFunc
// wasm_native_resolve_symbol

#[derive(Debug)]
struct AOTObjectData {
    name: String,
    // FIXME: mmap to rw => ro page
    // see aot_loader.c:2346
    // Why x86 & rv need MMAP_MAP_32BIT?
    // flush d cache
    data: MemMap,
}

// FIXME: mmap to rw => rx page
// flush i cache
// Why x86 & rv need MMAP_MAP_32BIT?
// WAMR say aot code and data in x86_64 must
// be in range 0 to 2G due to relocation for
// R_X86_64_32/32S/PC32 */
#[derive(Debug, Default)]
struct AOTTextSection {
    code: MemMap,
}

#[derive(Debug, Default)]
struct AOTFunctionSection {
    offset: Vec<usize>,
    index: Vec<u32>,
}

#[derive(Debug, Default)]
struct AOTExport {
    name: String,
    kind: u8,
    index: u32,
}

#[derive(Debug, Default)]
struct AOTRelocationSection {
    symbols: Vec<String>,
    groups: Vec<AOTRelocationGroup>,
}

#[derive(Debug, Default)]
struct AOTRelocationGroup {
    /// section name
    /// index of symbol's string
    index: u32,
    relocations: Vec<AOTRelocation>,
}

#[derive(Debug, Default)]
pub struct AOTRelocation {
    offset: usize,
    addend: usize,
    relocation_type: u32,
    index: u32,
}

struct AOTCustomSection;

enum AOTCustomSectionType {
    Raw = 0,
    NativeSymbol = 1,
    Name = 3,
}
