/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

use clap::Parser;
use color_eyre::Result;
use std::path::{Path, PathBuf};
use wasm_llvm::*;

#[derive(Debug, Parser)]
struct CliOptions {
    #[command(flatten)]
    compile: CompileOptions,
    #[arg(short)]
    /// Write the output file to this path.
    /// If the path is a directory, the file name of input file is append.
    /// The file extension of output file is set by format and target.
    /// the default output path is current dir.
    output: Option<PathBuf>,
    #[arg(short)]
    config: Option<PathBuf>, // TODO:
    intput: Vec<PathBuf>,
}

fn run(opt: CompileOptions, input: &Path, mut output: PathBuf) -> Result<()> {
    let ctx = inkwell::context::Context::create();
    eprintln!("> Read {:?}", input);
    let buf = std::fs::read(&input)?;
    let mut ctx = ParserContext::new(&ctx);
    ctx.parse_wasm_bytes(&buf)?;
    let module = ctx.parsing_core_wasm.unwrap();
    let module = module.module;
    let module = module.module;
    let format = opt.format;
    let cg = CodeGenContext::new(opt)?;
    let extension = format.extension(EnvOs::from(&cg.triple));
    output.set_extension(extension);
    cg.run_on(&module, &output)?;
    Ok(())
}

fn main() {
    color_eyre::install().unwrap();
    let opt = CliOptions::parse();
    let config = inkwell::targets::InitializationConfig::default();
    inkwell::targets::Target::initialize_all(&config);
    if opt.intput.len() > 1 && opt.output.as_deref().is_some_and(|p| !p.is_dir()) {
        eprintln!("Can't write multiple output to single file");
        return;
    }
    for input in opt.intput {
        let input = input.canonicalize().unwrap();
        let mut output = opt
            .output
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap());
        if output.is_dir() {
            output = output.join(input.file_name().unwrap());
        }
        run(opt.compile.clone(), &input, output).unwrap()
    }
}
