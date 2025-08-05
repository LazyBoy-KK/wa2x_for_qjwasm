// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::path::PathBuf;

use clap::Parser;
use wasm_llvm::*;

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct CliOptions {
    #[command(flatten)]
    compile: CompileOptions,
    #[command(flatten)]
    codegen: CodeGenOptions,
	#[arg(long)]
	/// only validate wasm modules
	validate_only: bool,
    #[arg(short)]
    /// Write the output file to this path.
    /// If the path is a directory, the file name of input file is append.
    /// The file extension of output file is set by format and target.
    /// the default output path is current dir.
    output: Option<PathBuf>,
    #[arg(short)]
    config: Option<PathBuf>, // TODO: parse config from file
    intput: Vec<PathBuf>,
}

fn main() {
    color_eyre::install().unwrap();
    pretty_env_logger::init();
    let opt = CliOptions::parse();
	if opt.validate_only {
		for input in opt.intput {
			#[cfg(not(target_family = "wasm"))]
			let input = input.canonicalize().unwrap();
			let buf = std::fs::read(input).unwrap();
			wasmparser::validate(&buf).unwrap();
		}
		return;
	}
    if opt.intput.len() > 1 && opt.output.as_deref().is_some_and(|p| !p.is_dir()) {
        eprintln!("Can't write multiple output to single file");
        return;
    }
    let cg = CodeGenContext::new(opt.compile.clone(), opt.codegen.clone()).unwrap();
    if opt.intput.is_empty() {
        use clap::CommandFactory;
        CliOptions::command().print_help().unwrap();
    }
    for input in opt.intput {
        #[cfg(not(target_family = "wasm"))]
        let input = input.canonicalize().unwrap();
        let mut output = opt
            .output
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap());
        if output.is_dir() {
            output = output.join(input.file_name().unwrap());
        }
        cg.compile(&input, output).unwrap();
    }
}
