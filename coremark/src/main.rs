#![feature(lazy_cell)]
#![feature(iterator_try_collect)]
#![feature(const_option)]
#![feature(ascii_char)]
#![feature(offset_of)]
#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(dead_code)]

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
use simple::{InstanceInner, VMContext};
use wasmparser::{
    DataKind, ElementItems, ElementKind, Encoding, ExternalKind, Operator, Parser, Payload,
    RefType, TypeRef,
};

mod engine;
mod instance;
mod jit;
mod linker;
mod loader;
mod memory;
mod metadata;
mod module;
mod parse;
mod send_sync_ptr;
mod serialize;
mod simple;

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
unsafe extern "C" fn args_sizes_get(
    vmctx: *mut VMContext,
    argc: MemPtr<u32>,
    argv_buf_size: MemPtr<u32>,
) -> i32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let args = &inst.wasi.as_ref().args;
        let argc_val = args.len();
        let argv_buf_size_val: usize = args.iter().map(|arg| arg.len() + 1).sum();
        let mem = inst.get_memory().unwrap();
        mem.get(argc).write(argc_val.try_into().unwrap());
        mem.get(argv_buf_size)
            .write(argv_buf_size_val.try_into().unwrap());
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_get"]
unsafe extern "C" fn args_get(
    vmctx: *mut VMContext,
    argv: MemPtr<u32>,
    argv_buf: MemPtr<u8>,
) -> i32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let args = &inst.wasi.as_ref().args;
        let mut argv_buf_guest = argv_buf.0;
        let mem = inst.get_memory().unwrap();
        let mut argv_buf = mem.get(argv_buf);
        let mut argv = mem.get(argv);
        for arg in args {
            argv.write(argv_buf_guest);
            let buf = std::slice::from_raw_parts_mut(argv_buf, arg.len());
            buf.copy_from_slice(arg.as_bytes());
            argv_buf.offset(arg.len() as isize).write(0);
            argv = argv.offset(1);
            argv_buf = argv_buf.offset(arg.len() as isize + 1);
            argv_buf_guest += arg.len() as u32 + 1;
        }
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.clock_time_get"]
unsafe extern "C" fn clock_time_get(
    vmctx: *mut VMContext,
    id: i32,
    _precision: i64,
    rp: MemPtr<u64>,
) -> i32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        const CLOCKID_REALTIME: i32 = 0;
        const CLOCKID_MONOTONIC: i32 = 1;

        let time = match id {
            CLOCKID_REALTIME => SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64,
            CLOCKID_MONOTONIC => inst.wasi.now.elapsed().as_nanos() as u64,
            _ => todo!("Not supported"),
        };
        let mem = inst.get_memory().unwrap();
        mem.get(rp).write(time);
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_close"]
unsafe extern "C" fn fd_close(_vmctx: *mut VMContext, fd: i32) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_fdstat_get"]
unsafe extern "C" fn fd_fdstat_get(vmctx: *mut VMContext, fd: i32, rp: MemPtr<u8>) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    InstanceInner::from_vmctx(vmctx, |inst| {
        let mem = inst.get_memory().unwrap();
        let mem = core::slice::from_raw_parts_mut(mem.get(rp), 24);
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
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_seek"]
unsafe extern "C" fn fd_seek(
    _vmctx: *mut VMContext,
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
unsafe extern "C" fn random_get(vmctx: *mut VMContext, ptr: MemPtr<u8>, size: u32) -> i32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let mem = inst.get_memory().unwrap();
        let buf = unsafe { std::slice::from_raw_parts_mut(mem.get(ptr), size as usize) };
        getrandom::getrandom(buf).unwrap();
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_sizes_get"]
unsafe extern "C" fn environ_sizes_get(
    vmctx: *mut VMContext,
    number: MemPtr<u32>,
    size: MemPtr<u32>,
) -> i32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let envs = &inst.wasi.as_ref().envs;
        let mem = inst.get_memory().unwrap();
        let num_val = envs.len();
        let size_val: usize = envs.iter().map(|(k, v)| k.len() + v.len() + 2).sum();
        unsafe {
            mem.get(number).write(num_val.try_into().unwrap());
            mem.get(size).write(size_val.try_into().unwrap());
        }
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_get"]
unsafe extern "C" fn environ_get(
    vmctx: *mut VMContext,
    env_ptr: MemPtr<u32>,
    env_buf_ptr: MemPtr<u8>,
) -> i32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let envs = &inst.wasi.as_ref().envs;
        let mem = inst.get_memory().unwrap();
        let mut env_buf_guest = env_buf_ptr.0;
        let mut env_ptr = mem.get(env_ptr);
        let mut env_buf_ptr = mem.get(env_buf_ptr);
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
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_write"]
unsafe extern "C" fn fd_write(
    vmctx: *mut VMContext,
    fd: i32,
    iovs_ptr: MemPtr<u32>,
    iovs_len: u32,
    rp: MemPtr<u32>,
) -> i32 {
    if fd > 2 {
        todo!("Unsupported fd: {}", fd);
    }
    InstanceInner::from_vmctx(vmctx, |inst| {
        let mem = inst.get_memory().unwrap();
        let mut size = 0u32;
        unsafe {
            let iov =
                std::slice::from_raw_parts(mem.get(iovs_ptr) as *mut [u32; 2], iovs_len as usize);
            for [ptr, len] in iov {
                let ptr: MemPtr<u8> = MemPtr(*ptr, PhantomData);
                let bytes = std::slice::from_raw_parts_mut(mem.get(ptr), *len as _);
                size += *len;
                print!("{}", String::from_utf8_lossy(bytes))
            }
            mem.get(rp).write(size);
        }
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.proc_exit"]
unsafe extern "C-unwind" fn proc_exit(vmctx: *mut VMContext, code: i32) -> () {
    if code != 0 {
        panic!("module exit with code: {code}")
    } else {
        std::process::exit(0)
    }
}

#[no_mangle]
unsafe extern "C" fn wasm_memory_grow(vmctx: *mut VMContext, size: u32) -> u32 {
    0
}

#[no_mangle]
unsafe extern "C-unwind" fn wasm_trap(vmctx: *mut VMContext, reason: u32) -> ! {
    panic!("trap with code {}", reason);
}

fn main() {
    color_eyre::install().unwrap();
    let dylib = std::env::args()
        .nth(1)
        .expect("first arg: path to so/dylib/dll");
    let config = crate::engine::Config::default();
    let engine = crate::engine::Engine::new(config).unwrap();
    let module = unsafe { crate::module::Module::from_aot_file(&engine, &dylib).unwrap() };
    let mut instance = crate::simple::InstanceInner::new(module.clone()).unwrap();
    unsafe { instance.as_mut().start(module).unwrap() }
}
