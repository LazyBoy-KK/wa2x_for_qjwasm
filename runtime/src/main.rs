// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::path::PathBuf;

use runtime::{Config, Engine, Instance, Module, Store, InstanceInner};

fn main() {
    let dylib = std::env::args()
        .nth(1)
        .expect("first arg: path to so/dylib/dll");
    let mut config = Config::default();
    config.aot_compiler = PathBuf::from("wasm-llvm");
    let engine = Engine::new(config).unwrap();
    let wasi = runtime::wasi::WasiState::new();
    let mut store = Store::new(&engine, wasi);
    let module = unsafe { Module::from_trusted_file(&engine, &dylib).unwrap() };
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    unsafe { instance.as_inner(&mut store).start().unwrap() };
    unsafe { instance.as_inner(&mut store).drop_manually() };
}
