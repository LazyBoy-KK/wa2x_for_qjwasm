#![feature(lazy_cell)]
#![feature(iterator_try_collect)]
#![feature(const_option)]

use std::{
    collections::HashMap,
    env,
    ffi::OsStr,
    marker::PhantomData,
    path::Path,
    ptr::null_mut,
    time::{Instant, SystemTime},
};

use color_eyre::{
    eyre::{bail, ensure},
    Result,
};
#[cfg(unix)]
use libloading::os::unix::Library;
#[cfg(windows)]
use libloading::os::windows::Library;
use wasmparser::{
    DataKind, ElementItems, ElementKind, Encoding, ExternalKind, Operator, Parser, Payload,
    RefType, TypeRef,
};

mod mem;

const PAGE_SIZE: usize = 2usize.pow(16u32);

#[repr(C)]
#[derive(Debug)]
struct Store {
    module: Box<Module>,
    instance: Box<WasiState>,
    memory_base: *mut u8,
    page_num: u32,
    global0: i32,
    table0_type: [u32; 7],
    table0_ptr: [u64; 7],
}

#[derive(Debug)]
struct Module {
    types: Vec<u32>,
    funcs: Vec<u64>,
    exports: HashMap<String, usize>,
}

impl Store {
    unsafe fn get<T>(&self, offset: MemPtr<T>) -> *mut T {
        self.memory_base.offset(offset.0 as isize) as _
    }
}

#[cfg(unix)]
fn load<P: AsRef<OsStr>>(dylib: P) -> Result<Library> {
    use libloading::os::unix::{RTLD_LOCAL, RTLD_NOW};
    let lib = unsafe { Library::open(Some(dylib), RTLD_NOW | RTLD_LOCAL) }?;
    Ok(lib)
}

#[cfg(windows)]
fn load<P: AsRef<OsStr>>(dylib: P) -> Result<Library> {
    let lib = unsafe { Library::new(dylib) }?;
    Ok(lib)
}

fn run<P: AsRef<Path>, P2: AsRef<OsStr>>(store: &mut Store, dylib: P2, wasm: P) -> Result<()> {
    let wasm = std::fs::read(wasm)?;
    let dylib = load(dylib)?;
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
                    eprint!(
                        "  (import \"{}\" \"{}\" (type {}))",
                        import.module, import.name, idx
                    );
                    if import.module != "wasi_snapshot_preview1" {
                        todo!("Unknown import module: {}", import.module);
                    }
                    if let Some(func) = WASI_SYMBOL_MAP.get(import.name) {
                        store.module.types.push(idx);
                        store.module.funcs.push(*func as u64);
                        eprintln!("  resolve to {:0x?}", func);
                    } else {
                        todo!("Unknown import function: {}.{}", import.module, import.name);
                    }
                }
            }
            Payload::FunctionSection(funcs) => {
                eprintln!("Function section parsed");
                for func in funcs.into_iter() {
                    let func_tyidx = func?;
                    let name = format!("func{}\0", store.module.funcs.len());
                    if let Ok(func_addr) = unsafe { dylib.get::<*const u8>(name.as_bytes()) } {
                        eprintln!(
                            "  func{} resolve to {:0x?}",
                            store.module.funcs.len(),
                            *func_addr
                        );
                        store.module.types.push(func_tyidx);
                        store.module.funcs.push(*func_addr as u64);
                    } else {
                        eprintln!("  func{} can't resolve", store.module.funcs.len(),);
                        store.module.types.push(func_tyidx);
                        store.module.funcs.push(0);
                    }
                }
            }
            Payload::TableSection(tables) => {
                eprintln!("Table section:");
                ensure!(tables.count() <= 1, "can't handle multi table");
                for table in tables.into_iter() {
                    let table = table?;
                    let len = if let Some(len) = table.ty.maximum {
                        len
                    } else {
                        eprintln!("Warning: table don't have a maximum size");
                        table.ty.initial
                    };
                    // FIXME: use len to alloc table
                    eprintln!("  table: {} {:?}", len, table);
                    ensure!(
                        table.ty.element_type == RefType::FUNCREF,
                        "can't handle table type"
                    );
                    // FIXME: handle table.init_expr
                }
            }
            Payload::MemorySection(memories) => {
                eprintln!("Memory section:");
                ensure!(memories.count() <= 1, "can't handle multi memory");
                for mem in memories.into_iter() {
                    let mem = mem?;
                    store.page_num = mem.initial as u32;
                    store.memory_base = store.setup_memory(store.page_num)?;
                    println!(
                        "  setup memory at {:0x?}, number of page: {:0x?}",
                        store.memory_base, store.page_num
                    );
                }
            }
            Payload::TagSection(_) => {
                todo!("WebAssembly Tag is not supported")
            }
            Payload::GlobalSection(globals) => {
                eprintln!("Global section:");
                for global in globals.into_iter() {
                    let global = global?;
                    let mut expr = global.init_expr.get_operators_reader();
                    let val = match expr.read()? {
                        Operator::I32Const { value } => value,
                        _ => todo!("not supported const value"),
                    };
                    eprintln!("  global: {:?}, initilize to {}", global, val);
                    store.global0 = val;
                }
            }
            Payload::ExportSection(exports) => {
                eprintln!("Export section:");
                for export in exports.into_iter() {
                    let export = export?;
                    eprintln!("  export: {:?}", export);
                    if export.kind == ExternalKind::Func {
                        store
                            .module
                            .exports
                            .insert(export.name.to_owned(), export.index as usize);
                    }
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
                            let types: Vec<_> = func
                                .iter()
                                .map(|&idx| store.module.types[idx as usize])
                                .collect();
                            let funcs: Vec<_> = func
                                .iter()
                                .map(|&idx| store.module.funcs[idx as usize])
                                .collect();
                            let start = offset as usize;
                            let end = start + func.len();
                            eprintln!("  elem: {}..{}", start, end);
                            eprintln!("  type: {:?}", types);
                            eprintln!("  funcs: {:0x?}", funcs);
                            store.table0_type[start..end].copy_from_slice(&types);
                            store.table0_ptr[start..end].copy_from_slice(&funcs);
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
            Payload::CodeSectionEntry(_code) => {
                // eprintln!("CodeSection parsed");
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
                            value as usize
                        } else {
                            bail!("can't parse offset")
                        };
                        eprintln!(
                            "Copy dataSction to {}..{}",
                            offset,
                            offset + data.data.len()
                        );
                        let target: &mut [u8] = unsafe {
                            std::slice::from_raw_parts_mut(
                                store.memory_base.offset(offset as _),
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
    let start = *store
        .module
        .exports
        .get("_start")
        .expect("module don't have _start");
    let start = store.module.funcs[start];
    let start: extern "C-unwind" fn(&mut Store) = unsafe { std::mem::transmute(start) };
    start(store);
    Ok(())
}

macros::register_function! {
    WASI_SYMBOL_MAP = [
        args_sizes_get,
        args_get,
        clock_time_get,
        fd_close,
        fd_fdstat_get,
        fd_seek,
        random_get,
        environ_sizes_get,
        environ_get,
        fd_write,
        proc_exit
    ]
}

#[derive(Debug)]
pub struct WasiState {
    args: Vec<String>,
    envs: Vec<(String, String)>,
    now: Instant,
}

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

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_sizes_get"]
extern "C" fn args_sizes_get(
    store: &mut Store,
    argc: MemPtr<u32>,
    argv_buf_size: MemPtr<u32>,
) -> i32 {
    let args = &store.instance.args;
    let argc_val = args.len();
    let argv_buf_size_val: usize = args.iter().map(|arg| arg.len() + 1).sum();
    unsafe {
        store.get(argc).write(argc_val.try_into().unwrap());
        store
            .get(argv_buf_size)
            .write(argv_buf_size_val.try_into().unwrap());
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_get"]
extern "C" fn args_get(store: &mut Store, argv: MemPtr<u32>, argv_buf: MemPtr<u8>) -> i32 {
    let args = &store.instance.args;
    unsafe {
        let mut argv_buf_guest = argv_buf.0;
        let mut argv_buf = store.get(argv_buf);
        let mut argv = store.get(argv);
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
extern "C" fn clock_time_get(store: &mut Store, id: i32, _precision: i64, rp: MemPtr<u64>) -> i32 {
    const CLOCKID_REALTIME: i32 = 0;
    const CLOCKID_MONOTONIC: i32 = 1;

    let time = match id {
        CLOCKID_REALTIME => SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64,
        CLOCKID_MONOTONIC => store.instance.now.elapsed().as_nanos() as u64,
        _ => todo!("Not supported"),
    };
    unsafe { store.get(rp).write(time) }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_close"]
extern "C" fn fd_close(_store: &mut Store, fd: i32) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_fdstat_get"]
extern "C" fn fd_fdstat_get(store: &mut Store, fd: i32, rp: MemPtr<u8>) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let mem = unsafe { std::slice::from_raw_parts_mut(store.get(rp), 24) };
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
extern "C" fn fd_seek(
    _store: &mut Store,
    fd: i32,
    _offset: i64,
    _whence: i32,
    _rp: MemPtr<u32>,
) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    todo!()
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.random_get"]
extern "C" fn random_get(store: &mut Store, ptr: MemPtr<u8>, size: u32) -> i32 {
    let buf = unsafe { std::slice::from_raw_parts_mut(store.get(ptr), size as usize) };
    getrandom::getrandom(buf).unwrap();
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_sizes_get"]
extern "C" fn environ_sizes_get(store: &mut Store, number: MemPtr<u32>, size: MemPtr<u32>) -> i32 {
    let envs = &store.instance.envs;
    let num_val = envs.len();
    let size_val: usize = envs.iter().map(|(k, v)| k.len() + v.len() + 2).sum();
    unsafe {
        store.get(number).write(num_val.try_into().unwrap());
        store.get(size).write(size_val.try_into().unwrap());
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_get"]
extern "C" fn environ_get(store: &mut Store, env_ptr: MemPtr<u32>, env_buf_ptr: MemPtr<u8>) -> i32 {
    let envs = &store.instance.envs;
    unsafe {
        let mut env_buf_guest = env_buf_ptr.0;
        let mut env_ptr = store.get(env_ptr);
        let mut env_buf_ptr = store.get(env_buf_ptr);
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
extern "C" fn fd_write(
    store: &mut Store,
    fd: i32,
    iovs_ptr: MemPtr<u32>,
    iovs_len: u32,
    rp: MemPtr<u32>,
) -> i32 {
    if fd > 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let mut size = 0u32;
    unsafe {
        let iov =
            std::slice::from_raw_parts(store.get(iovs_ptr) as *mut [u32; 2], iovs_len as usize);
        for [ptr, len] in iov {
            let ptr: MemPtr<u8> = MemPtr(*ptr, PhantomData);
            let bytes = std::slice::from_raw_parts_mut(store.get(ptr), *len as _);
            size += *len;
            print!("{}", String::from_utf8_lossy(bytes))
        }
        store.get(rp).write(size);
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.proc_exit"]
extern "C-unwind" fn proc_exit(_store: &mut Store, code: i32) -> () {
    if code != 0 {
        panic!("module exit with code: {code}")
    } else {
        std::process::exit(0)
    }
}

#[no_mangle]
extern "C" fn wasm_memory_grow(store: &mut Store, size: u32) -> u32 {
    store.grow(size)
}

#[no_mangle]
extern "C-unwind" fn wasm_trap(_store: &mut Store, reason: u32) -> ! {
    panic!("trap with code {}", reason);
}

fn main() {
    color_eyre::install().unwrap();
    let dylib = std::env::args()
        .nth(1)
        .expect("first arg: path to so/dylib/dll");
    let wasm = std::env::args().nth(2).expect("second arg: path to wasm");
    let mut store = Box::new(Store {
        module: Box::new(Module {
            types: vec![],
            funcs: vec![],
            exports: HashMap::new(),
        }),
        instance: Box::new(WasiState::new()),
        memory_base: null_mut(),
        page_num: 0,
        global0: 0,
        table0_type: Default::default(),
        table0_ptr: Default::default(),
    });
    run(&mut store, dylib, wasm).unwrap();
}
