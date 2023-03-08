mod arch;
mod exec;
mod native;
mod pal;
mod parse;
mod runtime;
mod sys;

pub use arch::*;
pub use exec::*;
pub use pal::*;
pub use parse::*;
pub use runtime::*;
pub use sys::*;

use sys::MemMap;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::{mem::size_of, result::Result as StdResult};

use snafu::prelude::*;

pub type Result<T> = StdResult<T, Error>;

#[derive(Debug, Snafu)]
#[non_exhaustive]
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
    #[snafu(display("Can't instance module, {msg}"))]
    InstanceError { msg: String },
    #[cfg(feature = "std")]
    IOError { source: std::io::Error },
    #[cfg(all(feature = "std", unix))]
    Errno { source: nix::Error },
    #[cfg(all(feature = "std", windows))]
    #[snafu(display("WIN32 Error {source:x?}"))]
    Errno { source: u32 },
}

// ====== Type define from WAMR ======
const AOT_MAGIC_NUMBER: u32 = u32::from_le_bytes([b'\0', b'a', b'o', b't']);
const AOT_CURRENT_VERSION: u32 = 3;
const E_VERSION_CURRENT: u32 = 1;
const AOT_FUNC_PREFIX: &'static str = "aot_func#";
const WASM_PAGESIZE: usize = 2usize.pow(16);

#[derive(Debug)]
#[repr(u8)]
pub enum OpCode {
    GetGlobal = 0x23,
    I32Const = 0x41,
    I64Const = 0x42,
    F32Const = 0x43,
    F64Const = 0x44,
    RefNull = 0xD0,
    FuncRef = 0xD2,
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

/// A Module define the following sections:
///
/// - functype
/// - func
/// - table
/// - mem
/// - global
/// - elem
/// - data
/// - import
/// - export
///
#[derive(Debug, Default)]
pub struct AOTModule {
    target_info: AOTTargetInfo,
    //imported_memory: Vec<AOTImportMemory>,
    memory: Vec<AOTMemory>,
    init_data: Vec<AOTMemInitData>,
    import_table: Vec<AOTImportTable>,
    table: Vec<AOTTable>,
    table_init_data: Vec<AOTTableInitData>,
    func_type: Vec<AOTFuncType>,
    import_globals: Vec<AOTImportGlobal>,
    globals: Vec<AOTGlobal>,
    global_data_size: usize,
    import_funcs: Vec<AOTImportFunc>,
    data_sections: Vec<AOTObjectData>,
    func_count: u32,
    start_func_index: Option<u32>,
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

/// spec 3.3.10
///
/// Const instruction is
///
/// - t.const c
/// - ref.null
/// - ref.func x
/// - global.get x, which x is index of a imported global
#[derive(Debug)]
enum AOTConstInstr {
    GlobalGet(u32),
    Const(WasmValue),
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
    init_size: u32,
    max_size: u32,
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

impl AOTTableInitData {
    fn is_active(&self) -> bool {
        (self.mode & 0b1) == 0b0
    }
    fn is_passive(&self) -> bool {
        (self.mode & 0b1) == 0b1
    }
    fn is_declarative(&self) -> bool {
        (self.mode & 0b11) == 0b11
    }
}

#[derive(Debug, Default)]
struct AOTFuncType {
    param: Vec<WasmType>,
    result: Vec<WasmType>,
    param_cell_num: usize,
    ret_cell_num: usize,
}

/// spec: https://www.w3.org/TR/wasm-core-2/binary/types.html#types
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WasmType {
    I32 = 0x7F,
    I64 = 0x7E,
    F32 = 0x7D,
    F64 = 0x7C,
    V128 = 0x7B,
    FuncRef = 0x70,
    ExternRef = 0x6F,
}

#[derive(Debug)]
pub enum WasmValue {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    V128(Box<[u64; 2]>),
    FuncRef(RefValue),
    ExternRef(RefValue),
}

#[derive(Debug)]
pub struct RefValue(pub u32);

impl RefValue {
    fn is_null(&self) -> bool {
        self.0 == u32::MAX
    }

    fn null() -> Self {
        Self(u32::MAX)
    }
}

impl WasmValue {
    fn get_type(&self) -> WasmType {
        match self {
            WasmValue::I32(_) => WasmType::I32,
            WasmValue::I64(_) => WasmType::I64,
            WasmValue::F32(_) => WasmType::F32,
            WasmValue::F64(_) => WasmType::F64,
            WasmValue::V128(_) => WasmType::V128,
            WasmValue::FuncRef(_) => WasmType::FuncRef,
            WasmValue::ExternRef(_) => WasmType::ExternRef,
        }
    }

    unsafe fn write(&self, ptr: *mut u8) {
        match self {
            WasmValue::I32(i) => (ptr as *mut i32).write_unaligned(*i),
            WasmValue::I64(i) => (ptr as *mut i64).write_unaligned(*i),
            WasmValue::F32(i) => (ptr as *mut f32).write_unaligned(*i),
            WasmValue::F64(i) => (ptr as *mut f64).write_unaligned(*i),
            WasmValue::V128(i) => (ptr as *mut [u64; 2]).write_unaligned(**i),
            WasmValue::FuncRef(RefValue(i)) => (ptr as *mut u32).write_unaligned(*i),
            WasmValue::ExternRef(RefValue(i)) => (ptr as *mut u32).write_unaligned(*i),
        }
    }
}

#[derive(Debug)]
struct AOTImportGlobal {
    module: String,
    name: String,
    val_type: WasmType,
    is_mutable: bool,
    data_offset: usize,
}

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
    data: MemMap,
}

#[derive(Debug, Default)]
struct AOTTextSection {
    code: MemMap,
}

#[derive(Debug, Default)]
struct AOTFunctionSection {
    offset: Vec<usize>,
    /// type index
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
    addend: isize,
    relocation_type: u32,
    index: u32,
}

struct AOTCustomSection;

enum AOTCustomSectionType {
    Raw = 0,
    NativeSymbol = 1,
    Name = 3,
}

#[test]
fn test2() {
    const HELLO: &'static str = "./tests/hello.amd64.aot";
    const ADD: &'static str = "./tests/add.amd64.aot";
    const CORE: &'static str = "./tests/coremark.aot";
    const CORE_NOPIC: &'static str = "./tests/coremark.nopic.aot";

    let file = std::fs::File::open(ADD).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();
    let module = alloc::sync::Arc::new(module);
    let inst = AOTInstance::new(module.clone()).unwrap();
    let env = WasmExecEnv::new(inst, 16384).unwrap();
    println!("{:#?}", module.export);
    let func0 = module.funcs.offset[0];
    println!("{:?}", module.func_type[module.funcs.index[0] as usize]);
    let offset: fn() =
        unsafe { core::mem::transmute(module.text.code.addr.offset(func0 as isize)) };
    offset();
    let func1 = module.funcs.offset[1];
    println!("{:?}", module.func_type[module.funcs.index[1] as usize]);
    let add: fn(*mut WasmExecEnv, i32, i32)-> i32 =
        unsafe { core::mem::transmute(module.text.code.addr.offset(func1 as isize)) };
    let res = add(env, 2, 5);
    println!("result of add: {}", res)
}
