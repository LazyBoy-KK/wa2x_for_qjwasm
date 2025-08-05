// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![allow(unused_mut)]

use runtime::wasi::WasiState;
use runtime::{wasi, AsContextMut, Linker, Result};
use std::ffi::{c_void, CStr};
use std::io::Write;
use std::ptr::NonNull;
use std::str::CharIndices;
use wasmparser::{FuncType, ValType};

use runtime::{Config, Engine, Func, Module, Store};

struct Lexer<'a> {
    src: &'a str,
    chars: CharIndices<'a>
}

impl<'a> Iterator for Lexer<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.chars.next() {
                Some((_, c)) if c.is_whitespace() => {}
                Some((start, c)) if !c.is_whitespace() => {
                    while let Some((end, c)) =  self.chars.next() {
                        if c.is_whitespace() {
                            return Some(&self.src[start..end])
                        }
                    }
                }
                _ => return None
            }
        }
    }
}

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
    let fd_prestat_get = Func::from_native_call(
        &mut store, 
        NonNull::new(wasi::fd_prestat_get as *mut c_void).unwrap(), 
        FuncType::new(
            [ValType::I32, ValType::I32],
            [ValType::I32]
        )
    );
    linker.define("wasi_snapshot_preview1", "fd_prestat_get", fd_prestat_get)?;
    let fd_prestat_dir_name = Func::from_native_call(
        &mut store, 
        NonNull::new(wasi::fd_prestat_dir_name as *mut c_void).unwrap(), 
        FuncType::new(
            [ValType::I32; 3],
            [ValType::I32]
        )
    );
    linker.define("wasi_snapshot_preview1", "fd_prestat_dir_name", fd_prestat_dir_name)?;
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
    let func_ty = FuncType::new([ValType::I32; 5], []);
    let read_graphics = Func::new(&mut store, func_ty, |mut caller, params, _| {
        let memory = caller.get_export("memory").unwrap().into_memory().unwrap();
        let file_ptr = params[0].i32().unwrap() as isize;
        let input_ptr = params[1].i32().unwrap() as isize;
        let data_rows = params[2].i32().unwrap() as usize;
        let data_cols = params[3].i32().unwrap() as usize;
        let major = params[4].i32().unwrap();

        let file_ptr = unsafe { memory.data(&mut caller).as_ptr().offset(file_ptr) };
        let filename = unsafe { CStr::from_ptr(file_ptr as _) }.to_str().unwrap();
        let file = std::fs::read(filename).unwrap();
        let file_str = String::from_utf8(file).unwrap();
        let mut lexer = Lexer {
            src: &file_str,
            chars: file_str.char_indices()
        };
        for _ in 0..4 {
            lexer.next();
        }

        let input_ptr = unsafe { memory.data(&mut caller).as_ptr().offset(input_ptr) };
        let input = unsafe { std::slice::from_raw_parts_mut(input_ptr as _, data_rows * data_cols) };
        if major == 0 {
            for i in 0..data_rows {
                for j in 0..data_cols {
                    input[i*data_cols+j] = lexer.next().unwrap().parse::<f32>().unwrap();
                }
            }
        } else {
            for i in 0..data_rows {
                for j in 0..data_cols {
                    input[j*data_rows+i] = lexer.next().unwrap().parse::<f32>().unwrap();
                }
            }
        }
        Ok(())
    });
    linker.define("graphics", "read_graphics", read_graphics)?;
    let func_ty = FuncType::new([ValType::I32; 6], []);
    let write_graphics = Func::new(&mut store, func_ty, |mut caller, params, _| {
        let memory = caller.get_export("memory").unwrap().into_memory().unwrap();
        let file_ptr = params[0].i32().unwrap() as isize;
        let input_ptr = params[1].i32().unwrap() as isize;
        let data_rows = params[2].i32().unwrap() as usize;
        let data_cols = params[3].i32().unwrap() as usize;
        let major = params[4].i32().unwrap();
        let data_range = params[5].i32().unwrap();

        let file_ptr = unsafe { memory.data(&mut caller).as_ptr().offset(file_ptr) };
        let filename = unsafe { CStr::from_ptr(file_ptr as _) }.to_str().unwrap();
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .open(filename).unwrap();
        let input_ptr = unsafe { memory.data(&mut caller).as_ptr().offset(input_ptr) };
        let input = unsafe { std::slice::from_raw_parts(input_ptr as *const f32, data_rows * data_cols) };
        file.write(b"P2\n").unwrap();
        file.write(format!("{data_cols} {data_rows}\n").as_bytes()).unwrap();
        file.write(format!("{data_range}\n").as_bytes()).unwrap();
        if major == 0 {
            for i in 0..data_rows {
                for j in 0..data_cols {
                    file.write(format!("{} ", input[i*data_cols+j] as i32).as_bytes()).unwrap();
                }
                file.write(b"\n").unwrap();
            }
        } else {
            for i in 0..data_rows {
                for j in 0..data_cols {
                    file.write(format!("{} ", input[j*data_rows+i] as i32).as_bytes()).unwrap();
                }
                file.write(b"\n").unwrap();
            }
        }
        Ok(())
    });
    linker.define("graphics", "write_graphics", write_graphics)?;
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
