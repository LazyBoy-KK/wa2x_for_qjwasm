// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{
    env, io::Write, prelude::rust_2021::*, time::{Instant, SystemTime}
};

use crate::{
    instance::{InstanceInner, MemPtr, VMContext},
    Caller,
};

macros::register_function! {
    pub WASI_SYMBOL_MAP = [
        args_sizes_get,
        args_get,
        clock_time_get,
        fd_close,
        fd_fdstat_get,
        fd_seek,
        fd_write,
        random_get,
        environ_sizes_get,
        environ_get,
        proc_exit
    ]
}

#[derive(Debug)]
pub struct WasiState {
    pub args: Vec<String>,
    pub envs: Vec<(String, String)>,
    pub now: Instant,
}

impl WasiState {
    #[cfg(feature = "std")]
    pub fn new() -> Self {
        Self {
            args: env::args().skip(1).collect(),
            envs: env::vars().collect(),
            now: Instant::now(),
        }
    }

    #[cfg(not(feature = "std"))]
    pub fn new() -> Self {
        Self {
            args: vec![],
            envs: vec![],
            now: Instant::now(),
        }
    }
}

pub trait WasiCtx {
    fn get(&self) -> &WasiState;
    fn get_mut(&mut self) -> &mut WasiState;
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_sizes_get"]
pub unsafe extern "C-unwind" fn args_sizes_get(
    vmctx: *mut VMContext,
    argc: MemPtr<u32>,
    argv_buf_size: MemPtr<u32>,
) -> i32 {
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        let args = &caller.data().args;
        let argc_val = args.len();
        let argv_buf_size_val: usize = args.iter().map(|arg| arg.len() + 1).sum();
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
        // let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
        mem.set(argc, argc_val.try_into().unwrap());
        mem.set(argv_buf_size, argv_buf_size_val.try_into().unwrap());
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.args_get"]
pub unsafe extern "C-unwind" fn args_get(
    vmctx: *mut VMContext,
    argv: MemPtr<u32>,
    argv_buf: MemPtr<u8>,
) -> i32 {
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        let args = &caller.data().args;
        let mut argv_buf_guest = argv_buf.guest_addr();
        // let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
        let mut argv_buf = mem.get(argv_buf);
        let mut argv = mem.get(argv);
        for arg in args {
            argv.write(argv_buf_guest);
            let buf = std::slice::from_raw_parts_mut(argv_buf, arg.len());
            buf.copy_from_slice(arg.as_bytes());
            argv_buf.add(arg.len()).write(0);
            argv = argv.offset(1);
            argv_buf = argv_buf.offset(arg.len() as isize + 1);
            argv_buf_guest += arg.len() as u32 + 1;
        }
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.clock_time_get"]
pub unsafe extern "C-unwind" fn clock_time_get(
    vmctx: *mut VMContext,
    id: i32,
    _precision: i64,
    rp: MemPtr<u64>,
) -> i32 {
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        const CLOCKID_REALTIME: i32 = 0;
        const CLOCKID_MONOTONIC: i32 = 1;

        let time = match id {
            CLOCKID_REALTIME => SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64,
            CLOCKID_MONOTONIC => caller.data().now.elapsed().as_nanos() as u64,
            _ => todo!("Not supported"),
        };
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
        mem.get(rp).write(time);
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_close"]
pub unsafe extern "C-unwind" fn fd_close(_vmctx: *mut VMContext, fd: i32) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    0i32
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_prestat_get"]
pub unsafe extern "C" fn fd_prestat_get(vmctx: *mut VMContext, _: i32, _: i32) -> i32 {
    todo!()
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_prestat_dir_name"]
pub unsafe extern "C" fn fd_prestat_dir_name(vmctx: *mut VMContext, _: i32, _: i32, _: i32) -> i32 {
    todo!()
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_fdstat_get"]
pub unsafe extern "C-unwind" fn fd_fdstat_get(
    vmctx: *mut VMContext,
    fd: i32,
    rp: MemPtr<u8>,
) -> i32 {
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
pub unsafe extern "C-unwind" fn fd_seek(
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
pub unsafe extern "C-unwind" fn random_get(
    vmctx: *mut VMContext,
    ptr: MemPtr<u8>,
    size: u32,
) -> i32 {
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
        let buf = unsafe { std::slice::from_raw_parts_mut(mem.get(ptr), size as usize) };
        getrandom::getrandom(buf).unwrap();
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.environ_sizes_get"]
pub unsafe extern "C-unwind" fn environ_sizes_get(
    vmctx: *mut VMContext,
    number: MemPtr<u32>,
    size: MemPtr<u32>,
) -> i32 {
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        let envs = &caller.data().envs;
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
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
pub unsafe extern "C-unwind" fn environ_get(
    vmctx: *mut VMContext,
    env_ptr: MemPtr<u32>,
    env_buf_ptr: MemPtr<u8>,
) -> i32 {
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        let envs = &caller.data().envs;
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
        let mut env_buf_guest = env_buf_ptr.guest_addr();
        let mut env_ptr = mem.get(env_ptr);
        let mut env_buf_ptr = mem.get(env_buf_ptr);
        for (k, v) in envs {
            env_ptr.write_unaligned(env_buf_guest);
            let buf = std::slice::from_raw_parts_mut(env_buf_ptr, k.len());
            buf.copy_from_slice(k.as_bytes());
            env_buf_ptr.add(k.len()).write_unaligned(b'=');
            env_buf_ptr = env_buf_ptr.offset(k.len() as isize + 1);
            let buf = std::slice::from_raw_parts_mut(env_buf_ptr, v.len());
            buf.copy_from_slice(v.as_bytes());
            env_buf_ptr.add(v.len()).write_unaligned(0);
            env_buf_ptr = env_buf_ptr.offset(v.len() as isize + 1);
            env_ptr = env_ptr.offset(1);
            env_buf_guest += (k.len() + v.len() + 2) as u32;
        }
        0i32
    })
}

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.fd_write"]
pub unsafe extern "C-unwind" fn fd_write(
    vmctx: *mut VMContext,
    fd: i32,
    iovs_ptr: MemPtr<u32>,
    iovs_len: u32,
    rp: MemPtr<u32>,
) -> i32 {
    if fd > 2 {
        todo!("Unsupported fd: {}", fd);
    }
    Caller::with(vmctx, |caller: Caller<'_, WasiState>| {
        let inner = caller.inner();
        let mem = inner.get_memory().unwrap();
        let mut size = 0u32;
        unsafe {
            let iov =
                std::slice::from_raw_parts(mem.get(iovs_ptr) as *mut [u32; 2], iovs_len as usize);
            for [ptr, len] in iov {
                let ptr: MemPtr<u8> = MemPtr::new(*ptr);
                let bytes = std::slice::from_raw_parts_mut(mem.get(ptr), *len as _);
                size += *len;
                if fd == 1 {
                    std::io::stdout().write(bytes).unwrap();
                } else {
                    std::io::stderr().write(bytes).unwrap();
                }
            }
            mem.get(rp).write(size);
        }
        0i32
    })
}

pub struct ProcExitCode(pub i32);

#[no_mangle]
#[export_name = "wasi_snapshot_preview1.proc_exit"]
pub unsafe extern "C-unwind" fn proc_exit(_vmctx: *mut VMContext, code: i32) -> ! {
    crate::panic_any(ProcExitCode(code))
}
