#![feature(lazy_cell)]
#![feature(iterator_try_collect)]

use std::{
    env,
    marker::PhantomData,
    ptr::{null, null_mut},
    sync::{LazyLock, OnceLock},
    time::{Instant, SystemTime},
};

use color_eyre::{
    eyre::{bail, ensure},
    Result,
};
use nix::sys::mman;
use wasmparser::{
    DataKind, ElementItems, ElementKind, Encoding, Operator, Parser, Payload, RefType, TypeRef,
};

#[no_mangle]
static mut memory_base: *mut u8 = null_mut();
#[no_mangle]
static mut memory_size: u32 = 1;
#[no_mangle]
static mut global0: i32 = 6320;

const PAGE_SIZE: usize = 2usize.pow(16u32);

static TABLE: OnceLock<Vec<u32>> = OnceLock::new();

fn init() -> Result<()> {
    let prot_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
    let mut map_flags = mman::MapFlags::MAP_ANON;
    map_flags |= mman::MapFlags::MAP_PRIVATE;
    let size = PAGE_SIZE.try_into().unwrap();
    let addr = unsafe { mman::mmap(None, size, prot_flags, map_flags, -1, 0) }?;
    unsafe {
        memory_base = addr as _;
        println!(
            "memory: {:0x?} {:0x?} {:0x?}",
            (&memory_base) as *const _,
            memory_base,
            memory_size
        );
    }
    let wasm = std::fs::read("../tests/printf/printf.wasm")?;
    let mut table0 = vec![];
    for payload in Parser::new(0).parse_all(&wasm) {
        match payload? {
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
                        }
                        wasmparser::Type::Array(_) => todo!("unimplemented phase 3 proposal: GC"),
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
                }
            }
            Payload::FunctionSection(funcs) => {
                eprintln!("Function section parsed");
            }
            Payload::TableSection(tables) => {
                eprintln!("Table section:");
                ensure!(tables.count() <= 1, "can't handle multi table");
                for table in tables.into_iter() {
                    let table = table?;
                    eprintln!("  table: {:?}", table);
                    ensure!(
                        table.ty.element_type == RefType::FUNCREF,
                        "can't handle table type"
                    );
                    table0 = vec![0u32; table.ty.initial as usize];
                }
            }
            Payload::MemorySection(memories) => {
                eprintln!("Memory section:");
                for mem in memories.into_iter() {
                    let mem = mem?;
                    eprintln!("  memory: {:?}", mem);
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
                }
            }
            Payload::ExportSection(exports) => {
                eprintln!("Export section:");
                for export in exports.into_iter() {
                    let export = export?;
                    eprintln!("  export: {:?}", export);
                }
            }
            Payload::StartSection { func, .. } => {
                eprintln!("Start section:");
                eprintln!("  start function: {}", func);
            }
            Payload::ElementSection(elems) => {
                eprintln!("Element section:");
                for elem in elems.into_iter() {
                    let elem = elem?;
                    eprintln!("  elem: {:?} {:?}", elem.ty, elem.range);
                    if let ElementKind::Active {
                        table_index,
                        offset_expr,
                    } = elem.kind
                    {
                        ensure!(
                            table_index == None || table_index == Some(0),
                            "don't supoort multi table"
                        );
                        let offset = offset_expr.get_operators_reader().read()?;
                        let offset = if let Operator::I32Const { value } = offset {
                            value
                        } else {
                            bail!("can't parse offset")
                        };
                        if let ElementItems::Functions(func) = elem.items {
                            let func: Vec<_> = func.into_iter().try_collect()?;
                            table0[offset as usize..].copy_from_slice(&func);
                        } else {
                            bail!("todo")
                        }
                    } else {
                        todo!("don't support this element section")
                    }
                }
            }
            Payload::DataCountSection { count, .. } => {
                eprintln!("Number of data sections: {count}");
            }
            Payload::CodeSectionStart { count, size, .. } => {
                eprintln!("Number of function: {count}");
                eprintln!("Size of code section: {size}");
            }
            Payload::CodeSectionEntry(code) => {
                eprintln!("CodeSection parsed");
            }
            Payload::DataSection(datas) => {
                for data in datas.into_iter() {
                    let data = data?;
                    if let DataKind::Active {
                        memory_index,
                        offset_expr,
                    } = data.kind
                    {
                        ensure!(memory_index == 0, "don't support multi memory");
                        let offset = offset_expr.get_operators_reader().read()?;
                        let offset = if let Operator::I32Const { value } = offset {
                            value
                        } else {
                            bail!("can't parse offset")
                        };
                        eprintln!("DataSction offset: {}", offset);
                        let target: &mut [u8] = unsafe {
                            std::slice::from_raw_parts_mut(
                                memory_base.offset(offset as _),
                                data.data.len(),
                            )
                        };
                        target.copy_from_slice(data.data);
                    }
                }
                eprintln!("DataSection parsed")
            }
            Payload::CustomSection(custom) => {
                eprintln!("CustomSection: {}", custom.name());
            }
            Payload::End(..) => {
                eprintln!("> Parsing WebAssembly core module completed")
            }
            p @ _ => todo!("unknown section: {:?}", p),
        }
    }
    println!("Table: {:?}", table0);
    TABLE.get_or_init(move || table0);
    Ok(())
}

pub struct WasiState {
    args: Vec<String>,
    envs: Vec<(String, String)>,
    now: Instant,
}

static STATE: LazyLock<WasiState> = LazyLock::new(|| WasiState::new());

impl WasiState {
    pub fn new() -> Self {
        Self {
            args: env::args().collect(),
            envs: env::vars().collect(),
            now: Instant::now(),
        }
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
struct MemPtr<T>(u32, PhantomData<T>);

impl<T> MemPtr<T> {
    unsafe fn get(self) -> *mut T {
        memory_base.offset(self.0 as isize) as _
    }
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_sizes_get"]
extern "C" fn args_sizes_get(argc: MemPtr<u32>, argv_buf_size: MemPtr<u32>) -> i32 {
    let args = &STATE.args;
    let argc_val = args.len();
    let argv_buf_size_val: usize = args.iter().map(|arg| arg.len() + 1).sum();
    unsafe {
        argc.get().write(argc_val.try_into().unwrap());
        argv_buf_size
            .get()
            .write(argv_buf_size_val.try_into().unwrap());
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_get"]
extern "C" fn args_get(argv: MemPtr<u32>, argv_buf: MemPtr<u8>) -> i32 {
    let args = &STATE.args;
    unsafe {
        let mut argv_buf_guest = argv_buf.0;
        let mut argv_buf = argv_buf.get();
        let mut argv = argv.get();
        for arg in args {
            argv.write(argv_buf_guest);
            let buf = std::slice::from_raw_parts_mut(argv_buf, arg.len());
            buf.copy_from_slice(arg.as_bytes());
            argv_buf.offset(arg.len() as isize).write(0);
            argv = argv.offset(1);
            argv_buf = argv_buf.offset(arg.len() as isize + 1);
            argv_buf_guest += arg.len() as u32 + 1;
        }
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.clock_time_get"]
extern "C" fn clock_time_get(id: i32, _precision: i64, rp: MemPtr<u64>) -> i32 {
    const CLOCKID_REALTIME: i32 = 0;
    const CLOCKID_MONOTONIC: i32 = 1;

    let time = match id {
        CLOCKID_REALTIME => SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64,
        CLOCKID_MONOTONIC => STATE.now.elapsed().as_nanos() as u64,
        _ => todo!("Not supported"),
    };
    unsafe { rp.get().write(time) }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_close"]
extern "C" fn fd_close(fd: i32) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_fdstat_get"]
extern "C" fn fd_fdstat_get(fd: i32, rp: MemPtr<u8>) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let mem = unsafe { std::slice::from_raw_parts_mut(rp.get(), 24) };
    mem[0] = 0x2; // fs_filetype: __WASI_FILETYPE_CHARACTER_DEVICE
    mem[1] = 0x0;
    mem[2] = 0x0; // fs_flags
    mem[3] = 0x0; // fs_flags
    for i in 4..8 {
        mem[i] = 0;
    }
    mem[8] = 0x1 | 1 << 6;
    for i in 9..23 {
        mem[i] = 0;
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_seek"]
extern "C" fn fd_seek(fd: i32, _offset: i64, _whence: i32, _rp: MemPtr<u32>) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    todo!()
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.random_get"]
extern "C" fn random_get(ptr: MemPtr<u8>, size: u32) -> i32 {
    let buf = unsafe { std::slice::from_raw_parts_mut(ptr.get(), size as usize) };
    getrandom::getrandom(buf).unwrap();
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_sizes_get"]
extern "C" fn environ_sizes_get(number: MemPtr<u32>, size: MemPtr<u32>) -> i32 {
    let envs = &STATE.envs;
    let num_val = envs.len();
    let size_val: usize = envs.iter().map(|(k, v)| k.len() + v.len() + 2).sum();
    unsafe {
        number.get().write(num_val.try_into().unwrap());
        size.get().write(size_val.try_into().unwrap());
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_get"]
extern "C" fn environ_get(env_ptr: MemPtr<u32>, env_buf_ptr: MemPtr<u8>) -> i32 {
    let envs = &STATE.envs;
    unsafe {
        let mut env_buf_guest = env_buf_ptr.0;
        let mut env_ptr = env_ptr.get();
        let mut env_buf_ptr = env_buf_ptr.get();
        for (k, v) in envs {
            env_ptr.write_unaligned(env_buf_guest);
            let buf = std::slice::from_raw_parts_mut(env_buf_ptr, k.len());
            buf.copy_from_slice(k.as_bytes());
            env_buf_ptr.offset(k.len() as isize).write_unaligned(b'=');
            env_buf_ptr = env_buf_ptr.offset(k.len() as isize + 1);
            let buf = std::slice::from_raw_parts_mut(env_buf_ptr, v.len());
            buf.copy_from_slice(v.as_bytes());
            env_buf_ptr.offset(v.len() as isize).write_unaligned(0);
            env_buf_ptr = env_buf_ptr.offset(v.len() as isize + 1);
            env_ptr = env_ptr.offset(1);
            env_buf_guest += (k.len() + v.len() + 2) as u32;
        }
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_write"]
extern "C" fn fd_write(fd: i32, iovs_ptr: MemPtr<u32>, iovs_len: u32, rp: MemPtr<u32>) -> i32 {
    if fd > 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let mut size = 0u32;
    unsafe {
        let iov = std::slice::from_raw_parts(iovs_ptr.get() as *mut [u32; 2], iovs_len as usize);
        for [ptr, len] in iov {
            let ptr: MemPtr<u8> = MemPtr(*ptr, PhantomData);
            let bytes = std::slice::from_raw_parts_mut(ptr.get(), *len as _);
            size += *len;
            print!("{}", String::from_utf8_lossy(bytes))
        }
        rp.get().write(size);
    }
    0i32
}

#[no_mangle]
extern "C" fn wasm_call_indirect(table_index: u32, index: u32, type_index: u32) -> *const () {
    if table_index != 0 {
        panic!("table_index: {table_index} != 0");
    }
    eprintln!("TODO: wasm_call_indirect {index} {type_index}, type is not checked !!!");
    let func = *TABLE.get().unwrap().get(index as usize).unwrap();
    match func {
        4 => func0 as _,
        5 => func1 as _,
        6 => func2 as _,
        7 => func3 as _,
        8 => func4 as _,
        9 => func5 as _,
        10 => func6 as _,
        _ => unreachable!(),
    }
}

extern "C" {
    fn func0();
    fn func1() -> i32;
    fn func2(_: i32) -> i32;
    fn func3(_: i32, _: i32, _: i32) -> i32;
    fn func4(_: i32, _: i32, _: i32) -> i32;
    fn func5(_: i32, _: i32, _: i32) -> i32;
    fn func6(_: i32, _: i64, _: i32) -> i64;
}

fn main() {
    color_eyre::install().unwrap();
    init().unwrap();
    unsafe { func0() };
}
