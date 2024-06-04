// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![allow(unused_mut)]

use runtime::wasi::WasiState;
use runtime::{wasi, AsContextMut, Linker, Result};
use std::ffi::c_void;
use std::ptr::NonNull;
use wasmparser::{FuncType, ValType};

use runtime::{Config, Engine, Func, Module, Store};

fn link_wasi(
    engine: &Engine,
    mut store: impl AsContextMut<Data = WasiState>,
) -> Result<Linker<WasiState>> {
    let mut linker = Linker::<WasiState>::new(engine);
    let args_sizes_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::args_sizes_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "args_sizes_get", args_sizes_get)?;
    let args_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::args_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "args_get", args_get)?;
    let clock_time_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::clock_time_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I64, ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "clock_time_get", clock_time_get)?;
    let fd_close = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::fd_close as *mut c_void).unwrap(),
        FuncType::new([ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "fd_close", fd_close)?;
    let fd_fdstat_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::fd_fdstat_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "fd_fdstat_get", fd_fdstat_get)?;
    let fd_seek = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::fd_seek as *mut c_void).unwrap(),
        FuncType::new(
            [ValType::I32, ValType::I64, ValType::I32, ValType::I32],
            [ValType::I32],
        ),
    );
    linker.define("wasi_snapshot_preview1", "fd_seek", fd_seek)?;
    let fd_write = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::fd_write as *mut c_void).unwrap(),
        FuncType::new(
            [ValType::I32, ValType::I32, ValType::I32, ValType::I32],
            [ValType::I32],
        ),
    );
    // let fd_write = Func::new(
    //     &mut store,
    //     FuncType::new(
    //         [ValType::I32, ValType::I32, ValType::I32, ValType::I32],
    //         [ValType::I32],
    //     ),
    //     |mut caller, params, result| {
    //         let mem = caller.get_export("memory").unwrap().into_memory().unwrap();
    //         let fd = params[0].i32().unwrap();
    //         let iovs_ptr = params[1].i32().unwrap() as usize;
    //         let iovs_len = params[2].i32().unwrap();
    //         let rp = params[3].i32().unwrap();

    //         if fd > 2 {
    //             todo!("Unsupported fd: {}", fd);
    //         }
    //         let mut size = 0u32;
    //         unsafe {
    //             let iov = std::slice::from_raw_parts(
    //                 mem.data_ptr(&mut caller).add(iovs_ptr) as *mut [u32; 2],
    //                 iovs_len as usize,
    //             );
    //             for [ptr, len] in iov {
    //                 let bytes = std::slice::from_raw_parts_mut(
    //                     mem.data_ptr(&mut caller).add(*ptr as _),
    //                     *len as _,
    //                 );
    //                 size += *len;
    //                 print!("{}", String::from_utf8_lossy(bytes))
    //             }
    //             mem.data_ptr(&mut caller)
    //                 .add(rp as usize)
    //                 .cast::<u32>()
    //                 .write(size);
    //         }
    //         result[0] = runtime::Val::I32(0);
    //         Ok(())
    //     },
    // );
    linker.define("wasi_snapshot_preview1", "fd_write", fd_write)?;
    let random_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::random_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "random_get", random_get)?;
    let environ_sizes_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::environ_sizes_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I32], [ValType::I32]),
    );
    linker.define(
        "wasi_snapshot_preview1",
        "environ_sizes_get",
        environ_sizes_get,
    )?;
    let environ_get = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::environ_get as *mut c_void).unwrap(),
        FuncType::new([ValType::I32, ValType::I32], [ValType::I32]),
    );
    linker.define("wasi_snapshot_preview1", "environ_get", environ_get)?;
    let proc_exit = Func::from_native_call(
        &mut store,
        NonNull::new(wasi::proc_exit as *mut c_void).unwrap(),
        FuncType::new([ValType::I32], []),
    );
    linker.define("wasi_snapshot_preview1", "proc_exit", proc_exit)?;
    Ok(linker)
}

fn main() {
    let dylib = std::env::args()
        .nth(1)
        .expect("first arg: path to so/dylib/dll");
    let mut config = Config::default();
    #[cfg(feature = "external_aot")]
    {
        config.aot_compiler = std::path::PathBuf::from("wasm-llvm");
    }
    // config.force_linkage = Some(runtime::ImportFuncLinkage::FuncRef);
    let engine = Engine::new(config).unwrap();
    let wasi = runtime::wasi::WasiState::new();
    let mut store = Store::new(&engine, wasi);
    let module = unsafe { Module::from_trusted_file(&engine, &dylib).unwrap() };
    let mut linker = link_wasi(&engine, &mut store).unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    let start = instance.get_func(&mut store, "_start").unwrap();
    start.call(&mut store, &[], &mut []).unwrap();
}
