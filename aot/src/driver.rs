/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use clap::{Parser, ValueEnum};
use color_eyre::{
    eyre::eyre,
    eyre::{bail, ContextCompat},
    Result,
};
use inkwell::{
    module::Module,
    passes::{PassManager, PassManagerBuilder},
    targets::{FileType, Target, TargetMachine, TargetTriple},
    OptimizationLevel,
};

use crate::{utils, ParserContext};

#[derive(Debug, Default, Parser, Clone)]
pub struct CompileOptions {
    #[arg(long)]
    pub target: Option<String>,
    #[arg(long = "mcpu")]
    pub cpu: Option<String>,
    #[arg(long = "mattr")]
    pub features: Option<String>,
    #[arg(short = 'O')]
    pub level: Option<u8>,
    #[arg(long, value_enum, default_value = "object")]
    pub format: Format,
}

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum Format {
    Dylib,
    Exe,
    #[default]
    Object,
    Asm,
    BC,
    LL,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PointerWidth {
    Bit32,
    Bit64
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum EnvOs {
    Unix,
    Windows,
    Apple,
}

impl EnvOs {
    fn host() -> EnvOs {
        if cfg!(target_os = "windows") {
            EnvOs::Windows
        } else if cfg!(target_vendor = "apple") {
            EnvOs::Apple
        } else {
            EnvOs::Unix
        }
    }
}

impl From<&TargetTriple> for EnvOs {
    fn from(value: &TargetTriple) -> Self {
        let string = value.as_str().to_string_lossy();
        if string.contains("windows") {
            EnvOs::Windows
        } else if string.contains("apple") || string.contains("darwin") || string.contains("ios") {
            EnvOs::Apple
        } else {
            EnvOs::Unix
        }
    }
}

impl Format {
    pub fn extension(&self, env: EnvOs) -> &'static str {
        match self {
            Format::LL => "ll",
            Format::BC => "bc",
            Format::Asm => match env {
                EnvOs::Windows => "asm",
                _ => "s",
            },
            Format::Object => match env {
                EnvOs::Windows => "obj",
                _ => "o",
            },
            Format::Dylib => match env {
                EnvOs::Windows => "dll",
                EnvOs::Apple => "dylib",
                EnvOs::Unix => "so",
            },
            Format::Exe => match env {
                EnvOs::Windows => "exe",
                _ => "",
            },
        }
    }
}

pub struct CodeGenContext {
    pub pm: PassManagerBuilder,
    pub tm: TargetMachine,
    pub triple: TargetTriple,
    pub format: Format,
    pub os: EnvOs,
}

impl CodeGenContext {
    pub fn new(opt: CompileOptions) -> Result<Self> {
        let (triple, os) = if let Some(t) = &opt.target {
            let triple = TargetTriple::create(t);
            let os = EnvOs::from(&triple);
            (triple, os)
        } else {
            (utils::get_default_target_triple(), EnvOs::host())
        };
        let features = opt.features.unwrap_or_else(|| {
            if opt.cpu.is_none() {
                utils::get_host_cpu_features()
            } else {
                String::new()
            }
        });
        let cpu = opt.cpu.unwrap_or_else(|| utils::get_host_cpu_name());
        let target = Target::from_triple(&triple).map_err(|e| eyre!("{}", e.to_string()))?;
        let level = match opt.level {
            Some(0) => OptimizationLevel::None,
            Some(1) => OptimizationLevel::Less,
            Some(3) => OptimizationLevel::Aggressive,
            _ => OptimizationLevel::Default,
        };
        let reloc_mode = inkwell::targets::RelocMode::PIC;
        let code_model = inkwell::targets::CodeModel::Small;
        let tm = target
            .create_target_machine(&triple, &cpu, &features, level, reloc_mode, code_model)
            .context("can't create target machine")?;
        let pm = PassManagerBuilder::create();
        pm.set_optimization_level(level);
        Ok(Self {
            pm,
            tm,
            triple,
            format: opt.format,
            os,
        })
    }

    pub fn compile(&self, input: &Path, mut output: PathBuf) -> Result<()> {
        eprintln!("> Read {:?}", input);
        let ctx = inkwell::context::Context::create();
        let buf = std::fs::read(&input)?;
        let mut ctx = ParserContext::new(&ctx);
        ctx.parse_wasm_bytes(&buf)?;
        let module = ctx.parsing_core_wasm.as_ref().unwrap();
        let module = &module.module.module;
        let extension = self.format.extension(EnvOs::from(&self.triple));
        output.set_extension(extension);
        self.run_on(&module, &output)?;
        Ok(())
    }

    pub fn run_on(&self, module: &Module<'_>, path: &Path) -> Result<()> {
        eprintln!("> Run LLVM Pass on module");
        let pm = PassManager::create(());
        self.pm.populate_module_pass_manager(&pm);
        pm.run_on(module);
        if let Err(e) = module.verify() {
            module
                .print_to_file(path)
                .map_err(|e| eyre!(e.to_string()))?;
            bail!("LLVM Module verfiy error: {}", e.to_string())
        }
        eprintln!("> Write output to {:?}", path);
        match self.format {
            Format::BC => {
                if !module.write_bitcode_to_path(path) {
                    bail!("Can't write bitcode");
                }
            }
            Format::LL => module
                .print_to_file(path)
                .map_err(|e| eyre!(e.to_string()))?,
            Format::Asm => self
                .tm
                .write_to_file(module, FileType::Assembly, path)
                .map_err(|e| eyre!(e.to_string()))?,
            Format::Object => self
                .tm
                .write_to_file(module, FileType::Object, path)
                .map_err(|e| eyre!(e.to_string()))?,
            Format::Dylib => {
                let tmpfile = tempfile::NamedTempFile::new()?;
                self.tm
                    .write_to_file(module, FileType::Object, tmpfile.path())
                    .map_err(|e| eyre!(e.to_string()))?;
                let mut cmd = match self.os {
                    EnvOs::Unix => {
                        let mut cmd = Command::new("ld");
                        cmd.arg("--hash-style=gnu")
                            .arg("--eh-frame-hdr")
                            .arg("-znow")
                            .arg("-zrelro")
                            .arg("-shared")
                            .arg(tmpfile.path())
                            .arg("-o")
                            .arg(path);
                        cmd
                    }
                    EnvOs::Apple => {
                        let mut cmd = Command::new("cc");
                        cmd.arg("-shared")
                            .arg("-undefined")
                            .arg("dynamic_lookup")
                            .arg(tmpfile.path())
                            .arg("-o")
                            .arg(path);
                        cmd
                    }
                    EnvOs::Windows => {
                        todo!("Currently, Windows is not supported")
                    }
                };
                let status = cmd.status()?;
                if !status.success() {
                    eprintln!("link failed: {}", status)
                }
            }
            Format::Exe => {
                todo!()
            }
        }
        Ok(())
    }
}
