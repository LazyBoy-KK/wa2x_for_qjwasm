// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::panic;
use std::process::Command;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "android" {
        build_for_android();
    } else {
        build()
    }
}

fn build_for_arm() {
    let llvm_lib_dir = std::env::var("LLVM_LIB_DIR").expect("Llvm lib dir not found");

    cc::Build::new()
        .cpp(true)
        .cpp_link_stdlib("c++_static")
        .include(format!("{llvm_lib_dir}/include"))
        .flag("-std=c++1z")
        .flag("-fno-exceptions")
        .flag("-fno-rtti")
        .flag("-funwind-tables")
        .flag("-Wno-unused-parameter")
        .flag("-D_GNU_SOURCE")
        .flag("-D__STDC_CONSTANT_MACROS")
        .flag("-D__STDC_FORMAT_MACROS")
        .flag("-D__STDC_LIMIT_MACROS")
        .flag("-Os")
        .file("cpp/util.cpp")
        .compile("llvm_wrapper");

    //println!("cargo:rustc-link-lib=dylib=c++abi");
    //println!("cargo:rustc-link-search={ndk_dir}/toolchains/llvm/prebuilt/linux-x86_64/lib/clang/17/lib/linux");
    //println!("cargo:rustc-link-lib=static=clang_rt.builtins-aarch64-android");
    let static_lib = vec![
        "LLVMWindowsManifest",
        "LLVMXRay",
        "LLVMLibDriver",
        "LLVMDlltoolDriver",
        "LLVMTextAPIBinaryReader",
        "LLVMCoverage",
        "LLVMLineEditor",
        "LLVMARMDisassembler",
        "LLVMARMAsmParser",
        "LLVMARMCodeGen",
        "LLVMARMDesc",
        "LLVMARMUtils",
        "LLVMARMInfo",
        "LLVMOrcDebugging",
        "LLVMOrcJIT",
        "LLVMWindowsDriver",
        "LLVMMCJIT",
        "LLVMJITLink",
        "LLVMInterpreter",
        "LLVMExecutionEngine",
        "LLVMRuntimeDyld",
        "LLVMOrcTargetProcess",
        "LLVMOrcShared",
        "LLVMDWP",
        "LLVMDebugInfoLogicalView",
        "LLVMDebugInfoGSYM",
        "LLVMOption",
        "LLVMObjectYAML",
        "LLVMObjCopy",
        "LLVMMCA",
        "LLVMMCDisassembler",
        "LLVMLTO",
        "LLVMPasses",
        "LLVMHipStdPar",
        "LLVMCFGuard",
        "LLVMCoroutines",
        "LLVMipo",
        "LLVMVectorize",
        "LLVMLinker",
        "LLVMInstrumentation",
        "LLVMFrontendOpenMP",
        "LLVMFrontendOffloading",
        "LLVMFrontendOpenACC",
        "LLVMFrontendHLSL",
        "LLVMFrontendDriver",
        "LLVMExtensions",
        "LLVMDWARFLinkerParallel",
        "LLVMDWARFLinkerClassic",
        "LLVMDWARFLinker",
        "LLVMGlobalISel",
        "LLVMMIRParser",
        "LLVMAsmPrinter",
        "LLVMSelectionDAG",
        "LLVMCodeGen",
        "LLVMTarget",
        "LLVMObjCARCOpts",
        "LLVMCodeGenTypes",
        "LLVMIRPrinter",
        "LLVMInterfaceStub",
        "LLVMFileCheck",
        "LLVMFuzzMutate",
        "LLVMScalarOpts",
        "LLVMInstCombine",
        "LLVMAggressiveInstCombine",
        "LLVMTransformUtils",
        "LLVMBitWriter",
        "LLVMAnalysis",
        "LLVMProfileData",
        "LLVMSymbolize",
        "LLVMDebugInfoBTF",
        "LLVMDebugInfoPDB",
        "LLVMDebugInfoMSF",
        "LLVMDebugInfoDWARF",
        "LLVMObject",
        "LLVMTextAPI",
        "LLVMMCParser",
        "LLVMIRReader",
        "LLVMAsmParser",
        "LLVMMC",
        "LLVMDebugInfoCodeView",
        "LLVMBitReader",
        "LLVMFuzzerCLI",
        "LLVMCore",
        "LLVMRemarks",
        "LLVMBitstreamReader",
        "LLVMBinaryFormat",
        "LLVMTargetParser",
        "LLVMTableGen",
        "LLVMSupport",
        "LLVMDemangle"
    ];

    let file_path = "/home/kotoba/github-code/llvm-project-llvmorg-18.1.8/install-armv7l/lib/";
    println!("cargo:rustc-link-search={file_path}");
    for lib in static_lib {
        let mut lib_path = String::from(file_path);
        lib_path.push_str("lib");
        lib_path.push_str(lib);
        lib_path.push_str(".a");
        if std::fs::exists(&lib_path).unwrap() {
            println!("cargo:rustc-link-lib=static={lib}");
        }
        if !std::fs::exists(&lib_path).unwrap() {
            panic!("{lib_path} not found");
        }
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
    let llvm_config = std::env::var("LLVM_CONFIG").unwrap_or_else(|_| "llvm-config-18".to_owned());
    let output = Command::new(&llvm_config)
        .arg("--cxxflags")
        .output()
        .unwrap();
    let output = String::from_utf8(output.stdout).unwrap();
    output.split_whitespace().map(ToOwned::to_owned).collect()
}
