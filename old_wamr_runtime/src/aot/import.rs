use std::{
    env,
    time::{Instant, SystemTime},
};

use super::*;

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
        proc_exit,
        poll_oneoff
    ]
}

pub(crate) fn lookup_builtin_function(
    module: &str,
    name: &str,
    _ty: &AOTFuncType,
) -> Option<*const u8> {
    if module != "wasi_snapshot_preview1" {
        return None;
    }
    WASI_SYMBOL_MAP.get(name).map(|p| *p as *const u8)
}

extern "C" fn poll_oneoff() {
    todo!()
}

extern "C" fn args_sizes_get(
    env: *mut WasmExecEnv,
    argc: *mut u32,
    argv_buf_size: *mut u32,
) -> i32 {
    let args = unsafe { &(*env).state.args };
    let argc_val = args.len();
    let argv_buf_size_val: usize = args.iter().map(|arg| arg.len() + 1).sum();
    unsafe {
        argc.write_unaligned(argc_val.try_into().unwrap());
        argv_buf_size.write_unaligned(argv_buf_size_val.try_into().unwrap());
    }
    0i32
}

extern "C" fn args_get(env: *mut WasmExecEnv, mut argv: *mut u32, mut argv_buf: *mut u8) -> i32 {
    let args = unsafe { &(*env).state.args };
    let mem_ptr = unsafe { (*env).get_memory().as_mut_ptr() };
    unsafe {
        let mut argv_buf_guest = argv_buf.sub_ptr(mem_ptr) as u32;
        for arg in args {
            argv.write_unaligned(argv_buf_guest);
            let buf = std::slice::from_raw_parts_mut(argv_buf, arg.len());
            buf.copy_from_slice(arg.as_bytes());
            argv_buf.offset(arg.len() as isize).write_unaligned(0);
            argv = argv.offset(1);
            argv_buf = argv_buf.offset(arg.len() as isize + 1);
            argv_buf_guest += arg.len() as u32 + 1;
        }
    }
    0i32
}

extern "C" fn clock_time_get(env: *mut WasmExecEnv, id: i32, _precision: i64, rp: *mut u64) -> i32 {
    const CLOCKID_REALTIME: i32 = 0;
    const CLOCKID_MONOTONIC: i32 = 1;

    let time = match id {
        CLOCKID_REALTIME => SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64,
        CLOCKID_MONOTONIC => unsafe { &(*env).state }.now.elapsed().as_nanos() as u64,
        _ => todo!("Not supported"),
    };
    unsafe { rp.write_unaligned(time) }
    0i32
}

extern "C" fn fd_close(_env: *mut WasmExecEnv, fd: i32) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    0i32
}

extern "C" fn fd_fdstat_get(_env: *mut WasmExecEnv, fd: i32, rp: *mut u8) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let mem = unsafe { std::slice::from_raw_parts_mut(rp, 24) };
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

extern "C" fn fd_seek(
    _env: *mut WasmExecEnv,
    fd: i32,
    _offset: i64,
    _whence: i32,
    _rp: *mut u32,
) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    todo!()
}

extern "C" fn random_get(_env: *mut WasmExecEnv, ptr: *mut u8, size: u32) -> i32 {
    let buf = unsafe { std::slice::from_raw_parts_mut(ptr, size as usize) };
    getrandom::getrandom(buf).unwrap();
    dbg!("");
    0i32
}

extern "C" fn environ_sizes_get(
    env: *mut WasmExecEnv,
    number: *mut u32,
    size: *mut u32,
) -> i32 {
    let envs = unsafe { &(*env).state.envs };
    let num_val = envs.len();
    let size_val: usize = envs.iter().map(|(k, v)| k.len() + v.len() + 2).sum();
    unsafe {
        number.write_unaligned(num_val.try_into().unwrap());
        size.write_unaligned(size_val.try_into().unwrap());
    }
    dbg!("");
    0i32
}

extern "C" fn environ_get(env: *mut WasmExecEnv, mut env_ptr: *mut u32, mut env_buf_ptr: *mut u8) -> i32 {
    let envs = unsafe { &(*env).state.envs };
    let mem_ptr = unsafe { (*env).get_memory().as_mut_ptr() };
    unsafe {
        let mut env_buf_guest = env_buf_ptr.sub_ptr(mem_ptr) as u32;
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
    dbg!("");
    0i32
}

extern "C" fn fd_write(
    env: *mut WasmExecEnv,
    fd: i32,
    iovs_ptr: *mut u32,
    iovs_len: u32,
    rp: *mut u32,
) -> i32 {
    if fd > 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let env = unsafe { &mut *env };
    let mut size = 0u32;
    let mem = env.get_memory();
    unsafe {
        let iov = std::slice::from_raw_parts(iovs_ptr as *mut [u32; 2], iovs_len as usize);
        for [ptr, len] in iov {
            let bytes = mem
                .get_mut(*ptr as usize..)
                .and_then(|arr| arr.get_mut(..*len as usize))
                .expect("pointer/length out of bounds");
            size += *len;
            print!("{}", String::from_utf8_lossy(bytes))
        }
        rp.write_unaligned(size);
    }
    0i32
}

fn proc_exit(val: i32) -> ! {
    std::process::exit(val)
}