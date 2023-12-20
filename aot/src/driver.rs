// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

use clap::{Parser, ValueEnum};
use color_eyre::{
    eyre::{bail, eyre, ContextCompat},
    Result,
};
use inkwell::{
    module::Module,
    passes::{PassManager, PassManagerBuilder},
    targets::{FileType, Target, TargetMachine, TargetTriple},
    OptimizationLevel,
};
use tempfile::NamedTempFile;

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
    #[arg(long, value_enum, default_value_t)]
    pub format: Format,
    /// temp directory for linker input (when output format is dylib)
    #[arg(long)]
    pub tmpdir: Option<PathBuf>,
    /// override the default linker (ld for Linux, cc for macOS, link.exe for
    /// Windows)
    #[arg(long)]
    pub linker: Option<String>,
    /// override the default linker flags. eg. "-shared -undefined
    /// dynamic_lookup" for macOS
    #[arg(long)]
    pub ldflags: Option<String>,
}

#[derive(Debug, Default, Parser, Clone)]
pub struct CodeGenOptions {
    /// force all import functions are linked as FuncRef
    #[arg(long, default_value = "false")]
    pub force_funcref: bool,
    #[arg(long, value_enum, default_value_t)]
    pub vmctx: VMContextMode,
    #[arg(long, value_enum, default_value_t)]
    pub bound_check: MemoryMode,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedCodeGenOptions {
    pub force_funcref: bool,
    pub vmctx_mode: VMContextMode,
    pub memory_mode: MemoryMode,
    pub pointer_width: PointerWidth,
}

impl From<ParsedCodeGenOptions> for CodeGenOptions {
    fn from(value: ParsedCodeGenOptions) -> Self {
        Self {
            force_funcref: value.force_funcref,
            vmctx: value.vmctx_mode,
            bound_check: value.memory_mode,
        }
    }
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

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum VMContextMode {
    /// use rdi/a0 as pointer register to vmctx struct
    #[default]
    FirstParam,
    /// use fs/tp as pointer register to vmctx struct
    ThreadLocal,
    /// use gs/gp as pointer register to vmctx struct
    GlobalPointer,
}

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum MemoryMode {
    /// no-check
    #[default]
    Hardware,
    /// check using conditional branch
    Branch,
    /// check using SoftMMU
    SoftMMU,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PointerWidth {
    Bit32,
    Bit64,
}

impl Default for PointerWidth {
    fn default() -> Self {
        #[cfg(target_pointer_width = "32")]
        return PointerWidth::Bit32;
        #[cfg(target_pointer_width = "64")]
        return PointerWidth::Bit64;
    }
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

impl From<&TargetTriple> for PointerWidth {
    fn from(value: &TargetTriple) -> Self {
        let string = value.as_str().to_string_lossy();
        if string.contains("64") {
            PointerWidth::Bit64
        } else {
            PointerWidth::Bit32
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

pub struct CodeGenContext {
    pub pm: PassManagerBuilder,
    pub tm: TargetMachine,
    pub opt: ParsedCodeGenOptions,
    pub triple: TargetTriple,
    pub format: Format,
    pub os: EnvOs,
    pub features: String,
    pub tmpdir: Option<PathBuf>,
    pub linker: Option<String>,
    pub ldflags: Vec<String>,
}

impl CodeGenContext {
    pub fn new(compile_opt: CompileOptions, codegen_opt: CodeGenOptions) -> Result<Self> {
        Self::init();
        let (triple, os) = if let Some(t) = &compile_opt.target {
            let triple = TargetTriple::create(t);
            let os = EnvOs::from(&triple);
            (triple, os)
        } else {
            (utils::get_default_target_triple(), EnvOs::host())
        };
        let features = compile_opt.features.unwrap_or_else(|| {
            if compile_opt.cpu.is_none() && compile_opt.target.is_none() {
                utils::get_host_cpu_features()
            } else {
                String::new()
            }
        });
        let cpu = compile_opt.cpu.unwrap_or_else(|| {
            if compile_opt.target.is_none() {
                utils::get_host_cpu_name()
            } else {
                String::new()
            }
        });
        log::debug!("Target triple: {}", triple.to_string());
        log::debug!("Target CPU: {}", cpu);
        log::debug!("Target features: {}", features);
        let target = Target::from_triple(&triple).map_err(|e| eyre!("{}", e.to_string()))?;
        let level = match compile_opt.level {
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
        let ldflags = if let Some(flags) = compile_opt.ldflags {
            flags.split_whitespace().map(ToOwned::to_owned).collect()
        } else {
            Vec::new()
        };
        let opt = ParsedCodeGenOptions {
            force_funcref: codegen_opt.force_funcref,
            vmctx_mode: codegen_opt.vmctx,
            memory_mode: codegen_opt.bound_check,
            pointer_width: PointerWidth::from(&triple),
        };
        if opt.pointer_width == PointerWidth::Bit32 {
            if opt.memory_mode == MemoryMode::Hardware {
                bail!("32bit CPU don't support hardware bround check")
            }
        }
        Ok(Self {
            pm,
            tm,
            opt,
            triple,
            format: compile_opt.format,
            os,
            features,
            tmpdir: compile_opt.tmpdir,
            linker: compile_opt.linker,
            ldflags,
        })
    }

    fn init() {
        static INITIALIZED: OnceLock<()> = OnceLock::new();
        INITIALIZED.get_or_init(|| {
            let config = inkwell::targets::InitializationConfig::default();
            #[cfg(feature = "target-x86")]
            inkwell::targets::Target::initialize_x86(&config);
            #[cfg(feature = "target-arm")]
            inkwell::targets::Target::initialize_arm(&config);
            #[cfg(feature = "target-aarch64")]
            inkwell::targets::Target::initialize_aarch64(&config);
            #[cfg(feature = "target-riscv")]
            inkwell::targets::Target::initialize_riscv(&config);
        });
    }

    pub fn parse_raw<'wasm, 'a: 'wasm>(
        llvm_ctx: &'wasm inkwell::context::Context,
        opt: ParsedCodeGenOptions,
        module_name: String,
        buf: &'a [u8],
    ) -> Result<(Module<'wasm>, Vec<u8>)> {
        if wasmparser::Parser::is_component(buf) {
            bail!("WebAssembly component is WIP")
        } else if wasmparser::Parser::is_core_wasm(buf) {
            let mut ctx = CoreWasmContext::new(&llvm_ctx, opt, module_name);
            ctx.parse_core_wasm_bytes(buf)?;
            let (module, metadata) = ctx.finish();
            Ok((module, metadata))
        } else {
            bail!("Unknown input file");
        }
    }

    pub fn compile(&self, input: &Path, mut output: PathBuf) -> Result<()> {
        let ctx = inkwell::context::Context::create();
        log::debug!("Read {:?}", input);
        let mut buf = std::fs::read(&input)?;
        let extension = self.format.extension(EnvOs::from(&self.triple));
        output.set_extension(extension);
        let filename = input
            .file_name()
            .context("can't get filename")?
            .to_string_lossy()
            .to_string();
        #[cfg(feature = "wat")]
        {
            const WASM_MAGIC: u32 = u32::from_le_bytes([b'\0', b'a', b's', b'm']);
            // length of vaid wat must lager than 4
            // some wasm binary is valid utf8
            if buf.len() >= 4 && u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) != WASM_MAGIC
            {
                if let Ok(wat) = core::str::from_utf8(&buf) {
                    buf = wat::parse_str(wat)?;
                }
            }
        }
        let (module, metadata) = Self::parse_raw(&ctx, self.opt.clone(), filename, &buf)?;
        self.run_on(&module)?;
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

    pub fn run_on(&self, module: &Module<'_>) -> Result<()> {
        log::debug!("Run LLVM Pass on module");
        let pm = PassManager::create(());
        self.pm.populate_module_pass_manager(&pm);
        pm.run_on(&module);
        if let Err(e) = module.verify() {
            bail!(
                "LLVM Module verfiy error: {}\nmodule:{}\n",
                e.to_string(),
                module.to_string()
            )
        }
        Ok(())
    }

    pub fn output_module(&self, module: &Module<'_>, metadata: &[u8], path: &Path) -> Result<()> {
        log::debug!("Write output to {:?}", path);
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
                let (object_tmp, metadata_tmp) = if let Some(dir) = self.tmpdir.as_deref() {
                    (NamedTempFile::new_in(dir)?, NamedTempFile::new_in(dir)?)
                } else {
                    (NamedTempFile::new()?, NamedTempFile::new()?)
                };
                self.create_metadata_object(metadata, metadata_tmp.path())?;
                self.tm
                    .write_to_file(module, FileType::Object, object_tmp.path())
                    .map_err(|e| eyre!(e.to_string()))?;
                let mut cmd = match self.os {
                    EnvOs::Linux => {
                        let mut cmd = Command::new(self.linker.as_deref().unwrap_or("ld"));
                        if self.ldflags.is_empty() {
                            cmd.arg("--hash-style=gnu")
                                .arg("--eh-frame-hdr")
                                .arg("-znow")
                                .arg("-zrelro")
                                .arg("-shared");
                        } else {
                            for arg in &self.ldflags {
                                cmd.arg(arg);
                            }
                        }
                        cmd.arg(object_tmp.path())
                            .arg(metadata_tmp.path())
                            .arg("-o")
                            .arg(path);
                        cmd
                    }
                    EnvOs::Apple => {
                        // We need cc to find dyld_stub_binder and other files from
                        // macOS/iOS SDK
                        let mut cmd = Command::new(self.linker.as_deref().unwrap_or("cc"));
                        if self.ldflags.is_empty() {
                            cmd.arg("-shared").arg("-undefined").arg("dynamic_lookup");
                        } else {
                            for arg in &self.ldflags {
                                cmd.arg(arg);
                            }
                        }
                        cmd.arg(object_tmp.path())
                            .arg(metadata_tmp.path())
                            .arg("-o")
                            .arg(path);
                        cmd
                    }
                    EnvOs::Windows => {
                        // TODO: handle LLVM lld-link/link.exe/mingw64 GNU binutils ld
                        // generate def file from runtime and convert to import library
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
