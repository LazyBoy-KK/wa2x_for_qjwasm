// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use inkwell::{
    builder::Builder,
    targets::{TargetMachine, TargetTriple},
    values::{AsValueRef, FunctionValue},
};

#[cfg(not(feature = "disable-alltargets-init"))]
use inkwell::{targets::Target, targets::InitializationConfig};

#[cfg(not(target_family = "wasm"))]
pub fn get_default_target_triple() -> TargetTriple {
    TargetMachine::get_default_triple()
}

#[cfg(target_family = "wasm")]
pub fn get_default_target_triple() -> TargetTriple {
    panic!("target triple is needed")
}

#[cfg(not(target_family = "wasm"))]
pub fn get_host_cpu_name() -> String {
    TargetMachine::get_host_cpu_name().to_string()
}

#[cfg(target_family = "wasm")]
pub fn get_host_cpu_name() -> String {
    panic!("host cpu is needed");
}

#[cfg(not(target_family = "wasm"))]
pub fn get_host_cpu_features() -> String {
    TargetMachine::get_host_cpu_features().to_string()
}

#[cfg(target_family = "wasm")]
pub fn get_host_cpu_features() -> String {
    panic!("host cpu features is needed");
}

pub fn set_dso_local(global: FunctionValue, local: bool) {
    extern "C" {
        fn RustLLVMSetDSOLocal(global: llvm_sys::prelude::LLVMValueRef, local: bool);
    }
    unsafe { RustLLVMSetDSOLocal(global.as_global_value().as_value_ref(), local) }
}

pub fn builder_set_fp_constrained(builder: &Builder<'_>) {
    extern "C" {
        fn RustBuilderSetFPConstrained(builder: llvm_sys::prelude::LLVMBuilderRef);
    }
    unsafe { RustBuilderSetFPConstrained(builder.as_mut_ptr()) }
}
