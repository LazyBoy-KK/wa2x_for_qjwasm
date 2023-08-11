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
    eyre::{bail, ContextCompat, anyhow},
    Result,
};
use inkwell::{
    passes::{PassManager, PassManagerBuilder},
    targets::{FileType, Target, TargetMachine, TargetTriple},
    OptimizationLevel,
};

use crate::{utils, wasm::CoreWasmContext};

const METADATA_SECTION_NAME: &[u8] = b".wasm";
const METADATA_SYMBOL_NAME: &[u8] = b"__wasm";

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
    #[arg(long, value_enum, default_value = "dylib")]
    pub format: Format,
}

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum Format {
    #[default]
    Dylib,
    Exe,
    Object,
    Asm,
    BC,
    LL,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PointerWidth {
    Bit32,
    Bit64,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum EnvOs {
    Linux,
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
            EnvOs::Linux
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
            EnvOs::Linux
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
                EnvOs::Linux => "so",
            },
            Format::Exe => match env {
                EnvOs::Windows => "exe",
                _ => "",
            },
        }
    }
}


pub struct InkwellContext(inkwell::context::Context);

impl InkwellContext {
    pub fn new() -> Self {
        Self (
            inkwell::context::Context::create()
        )
    }
}

pub struct InkwellModule<'ctx>(inkwell::module::Module<'ctx>);

impl<'ctx> InkwellModule<'ctx> {
    pub fn get_jit_execution_engine(&self) -> Result<InkwellExecutionEngine> {
        Ok(InkwellExecutionEngine(
            self.0.create_jit_execution_engine(inkwell::OptimizationLevel::None)
                .map_err(|e| anyhow!("{e:?}"))?
        ))
    }
}

pub struct InkwellExecutionEngine<'ctx>(inkwell::execution_engine::ExecutionEngine<'ctx>);

impl<'ctx> InkwellExecutionEngine<'ctx> {
    pub fn get_function_address(&self, name: &str) -> Result<usize> {
        Ok(self.0.get_function_address(name)?)
    }
}

pub struct CodeGenContext {
    pub pm: PassManagerBuilder,
    pub tm: TargetMachine,
    pub triple: TargetTriple,
    pub format: Format,
    pub os: EnvOs,
    pub features: String,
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
            if opt.cpu.is_none() && opt.target.is_none() {
                utils::get_host_cpu_features()
            } else {
                String::new()
            }
        });
        let cpu = opt.cpu.unwrap_or_else(|| {
            if opt.target.is_none() {
                utils::get_host_cpu_name()
            } else {
                String::new()
            }
        });
        eprintln!("> Target triple: {}", triple.to_string());
        eprintln!("> Target CPU: {}", cpu);
        eprintln!("> Target features: {}", features);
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
            features,
        })
    }

    pub(crate) fn load_file(&self, input: &Path) -> Result<Vec<u8>> {
        eprintln!("> Read {:?}", input);
        let buf = std::fs::read(&input)?;
        Ok(buf)
    }

    pub fn parse_raw<'wasm>(
        llvm_ctx: &'wasm InkwellContext, 
        module_name: String, 
        buf: &'wasm [u8],
    ) -> Result<(InkwellModule<'wasm>, Vec<u8>)> {
        if wasmparser::Parser::is_component(buf) {
            bail!("WebAssembly component is WIP")
        } else if wasmparser::Parser::is_core_wasm(buf) {
            let mut ctx = CoreWasmContext::new(&llvm_ctx.0, module_name);
            ctx.parse_core_wasm_bytes(buf)?;
            let (module, metadata) = ctx.finish();
            Ok((InkwellModule(module), metadata))
        } else {
            bail!("Unknown input file");
        }
    }

    pub fn compile(&self, input: &Path, mut output: PathBuf) -> Result<()> {
        let ctx = InkwellContext::new();
        let buf = self.load_file(&input)?;
        let extension = self.format.extension(EnvOs::from(&self.triple));
        output.set_extension(extension);
        let filename = input
                .file_name()
                .context("can't get filename")?
                .to_string_lossy()
                .to_string();
        let (module, metadata) = Self::parse_raw(&ctx, filename, &buf)?;
        Self::run_on(&self.pm, &module)?;
        self.output_module(&module, &metadata, &output)?;
        Ok(())
    }

    pub fn create_metadata_object(&self, metadata: &[u8], path: &Path) -> Result<()> {
        use object::{
            elf,
            write::{Object, Symbol},
            Architecture, BinaryFormat, FileFlags, SymbolFlags,
        };
        let format = match self.os {
            EnvOs::Apple => BinaryFormat::MachO,
            EnvOs::Windows => BinaryFormat::Coff,
            EnvOs::Linux => BinaryFormat::Elf,
        };
        let triple = self.triple.as_str().to_string_lossy().to_lowercase();
        let arch = if triple.starts_with("x86_64") {
            Architecture::X86_64
        } else if triple.starts_with("riscv32") {
            Architecture::Riscv32
        } else if triple.starts_with("riscv64") {
            Architecture::Riscv64
        } else if triple.starts_with("aarch64") || triple.starts_with("arm64") {
            Architecture::Aarch64
        } else if triple.starts_with("arm") || triple.starts_with("thumb") {
            Architecture::Arm
        } else if triple.starts_with("i386") {
            Architecture::I386
        } else {
            todo!("Unknown triple: {}", triple) // mips, power, sparc, loongarch
        };
        let mut obj = Object::new(format, arch, object::Endianness::Little);
        if triple.starts_with("riscv") {
            // Note: https://github.com/riscv-non-isa/riscv-elf-psabi-doc/blob/v1.0/riscv-elf.adoc#elf-object-files
            let mut e_flags = 0;
            if self.features.contains("+c") {
                e_flags |= elf::EF_RISCV_RVC;
            }
            if self.features.contains("+d") {
                e_flags |= elf::EF_RISCV_FLOAT_ABI_DOUBLE
            } else if self.features.contains("+f") {
                e_flags |= elf::EF_RISCV_FLOAT_ABI_SINGLE
            } else {
                e_flags |= elf::EF_RISCV_FLOAT_ABI_SOFT
            }
            obj.flags = FileFlags::Elf {
                os_abi: elf::ELFOSABI_NONE,
                abi_version: 0,
                e_flags,
            };
        }
        let section = obj.add_section(
            obj.segment_name(object::write::StandardSegment::Data)
                .to_vec(),
            METADATA_SECTION_NAME.to_vec(),
            object::SectionKind::ReadOnlyData,
        );
        let offset = obj.append_section_data(section, &(metadata.len() as u32).to_le_bytes(), 4);
        obj.append_section_data(section, metadata, 1);
        obj.add_symbol(Symbol {
            name: METADATA_SYMBOL_NAME.to_vec(),
            value: offset,
            size: (metadata.len() + 4) as _,
            kind: object::SymbolKind::Data,
            scope: object::SymbolScope::Dynamic,
            weak: false,
            section: object::write::SymbolSection::Section(section),
            flags: SymbolFlags::None,
        });
        let contents = obj.write()?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    pub fn run_on(pmb: &PassManagerBuilder, module: &InkwellModule<'_>) -> Result<()> {
        eprintln!("> Run LLVM Pass on module");
        let pm = PassManager::create(());
        pmb.populate_module_pass_manager(&pm);
        pm.run_on(&module.0);
        if let Err(e) = module.0.verify() {
            // module
            //     .print_to_file(path)
            //     .map_err(|e| eyre!(e.to_string()))?;
            bail!("LLVM Module verfiy error: {}", e.to_string())
        }
        Ok(())
    }

    pub fn output_module(&self, module: &InkwellModule<'_>, metadata: &[u8], path: &Path) -> Result<()> {
        eprintln!("> Write output to {:?}", path);
        let module = &module.0;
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
            Format::Object => {
                let mut meta_path = path.to_owned();
                meta_path.set_extension("meta.wasm");
                std::fs::write(meta_path, metadata)?;
                let mut meta_path = path.to_owned();
                meta_path.set_extension("meta.o");
                self.create_metadata_object(metadata, &meta_path)?;
                self.tm
                    .write_to_file(module, FileType::Object, path)
                    .map_err(|e| eyre!(e.to_string()))?
            }
            Format::Dylib => {
                let object_tmp = tempfile::NamedTempFile::new()?;
                let metadata_tmp = tempfile::NamedTempFile::new()?;
                self.create_metadata_object(metadata, metadata_tmp.path())?;
                self.tm
                    .write_to_file(module, FileType::Object, object_tmp.path())
                    .map_err(|e| eyre!(e.to_string()))?;
                let mut cmd = match self.os {
                    EnvOs::Linux => {
                        let mut cmd = Command::new("ld");
                        cmd.arg("--hash-style=gnu")
                            .arg("--eh-frame-hdr")
                            .arg("-znow")
                            .arg("-zrelro")
                            .arg("-shared")
                            .arg(object_tmp.path())
                            .arg(metadata_tmp.path())
                            .arg("-o")
                            .arg(path);
                        cmd
                    }
                    EnvOs::Apple => {
                        // We need cc to find dyld_stub_binder and other files from
                        // macOS/iOS SDK
                        let mut cmd = Command::new("cc");
                        cmd.arg("-shared")
                            .arg("-undefined")
                            .arg("dynamic_lookup")
                            .arg(object_tmp.path())
                            .arg(metadata_tmp.path())
                            .arg("-o")
                            .arg(path);
                        cmd
                    }
                    EnvOs::Windows => {
                        // TODO: handle LLVM lld-link/link.exe/mingw64 GNU binutils ld
                        // TODO: generate def file from runtime and convert to import library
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
