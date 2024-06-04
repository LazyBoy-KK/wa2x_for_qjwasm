// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::process::Command;

fn main() {
    let mut cmd = cc::Build::new();
    cmd.cpp(true);
    for arg in llvm_config() {
        cmd.flag(&arg);
    }
    cmd.flag("-Wno-unused-parameter");
    cmd.file("cpp/util.cpp").compile("llvm_wrapper");
}

fn llvm_config() -> Vec<String> {
    let llvm_config = std::env::var("LLVM_CONFIG").unwrap_or_else(|_| "llvm-config".to_owned());
    let output = Command::new(&llvm_config)
        .arg("--cxxflags")
        .output()
        .unwrap();
    let output = String::from_utf8(output.stdout).unwrap();
    output
        .split_whitespace()
        .into_iter()
        .map(ToOwned::to_owned)
        .collect()
}
