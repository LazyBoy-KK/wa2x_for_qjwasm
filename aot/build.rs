// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::process::Command;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "android" {
        build_for_android();
    } else {
        build()
    }
}

fn build() {
    let mut cmd = cc::Build::new();
    cmd.cpp(true);
    for arg in llvm_config() {
        cmd.flag(&arg);
    }
    cmd.flag("-Wno-unused-parameter");
    cmd.file("cpp/util.cpp").compile("llvm_wrapper");
}

fn build_for_android() {
    let llvm_lib_dir = std::env::var("LLVM_LIB_DIR").expect("Llvm lib dir not found");
    let ndk_dir = std::env::var("NDK").expect("Android ndk not found");

    cc::Build::new()
        .cpp(true)
        .cpp_link_stdlib("c++_static")
        .include(format!("{llvm_lib_dir}/include"))
        .flag("-std=c++17")
        .flag("-fno-exceptions")
        .flag("-fno-rtti")
        .flag("-fdata-sections")
        .flag("-ffunction-sections")
        .flag("-fno-asynchronous-unwind-tables")
        .flag("-fomit-frame-pointer")
        .flag("-fno-unwind-tables")
        .flag("-Wno-unused-parameter")
        .flag("-Os")
        .file("cpp/util.cpp")
        .compile("llvm_wrapper");
    
    println!("cargo:rustc-link-lib=dylib=c++abi");
    println!("cargo:rustc-link-search={ndk_dir}/toolchains/llvm/prebuilt/linux-x86_64/lib/clang/17/lib/linux");
    println!("cargo:rustc-link-lib=static=clang_rt.builtins-aarch64-android");

    link_llvm();
}

fn link_llvm() {
    let llvm_lib_dir = std::env::var("LLVM_LIB_DIR").expect("Llvm lib dir not found");
    
    println!("cargo:rustc-link-search={llvm_lib_dir}/lib");
    let dir = std::fs::read_dir(std::path::PathBuf::from(llvm_lib_dir).join("lib")).unwrap();
    for file in dir {
        let file = file.unwrap();
        let file_name = file.file_name().into_string().unwrap();
        if file_name.ends_with(".a") {
            println!("cargo:rustc-link-lib=static={}", &file_name[3..file_name.len() - 2]);
        }
    }
}

fn llvm_config() -> Vec<String> {
    let llvm_config = std::env::var("LLVM_CONFIG").unwrap_or_else(|_| "llvm-config".to_owned());
    let output = Command::new(&llvm_config)
        .arg("--cxxflags")
        .output()
        .unwrap();
    let output = String::from_utf8(output.stdout).unwrap();
    output.split_whitespace().map(ToOwned::to_owned).collect()
}
