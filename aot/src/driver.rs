// Copyright (C) 2023-2024 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{
    fmt::Display,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

use clap::{builder::PossibleValue, Parser, ValueEnum};
use color_eyre::{
    eyre::{bail, eyre, ContextCompat},
    Result,
};
use inkwell::{
    attributes::{Attribute, AttributeLoc},
    module::Module,
    passes::PassBuilderOptions,
    targets::{FileType, Target, TargetMachine, TargetTriple},
    OptimizationLevel,
};
use object::Architecture;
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
    #[arg(short = 'O', long = "opt", value_enum, default_value_t)]
    pub level: OptimizationOption,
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
    /// force all import functions are linked as gaven linkage
    #[arg(long)]
    pub force_linkage: Option<Linkage>,
    /// which register is used as vmctx
    #[arg(long, value_enum, default_value_t)]
    pub vmctx_mode: VMContextMode,
    /// mode of bound check
    #[arg(long, value_enum, default_value_t)]
    pub bound_check: MemoryMode,
    /// disable check divided by zero,
    /// force to enable on non-x86 arch, as they don't have hardware interger exception
    #[arg(long)]
    pub disable_check_divided_by_zero: bool,
    /// use 32bit softmmu PTE on 64bit cpu
    #[arg(long)]
    pub softmmu_use_32bit_pte: bool,
    /// Don't follow IEEE float semantics to generate faster code
    #[arg(long)]
    pub enable_fastfp: bool,
    /// v128 type is needed align to 16 bytes
    #[arg(long)]
    pub enable_simd_strict_align: bool,
    /// when bound_check is Hardware, don't do branch bound check
    /// on memory.fill and memory.copy
    #[arg(long)]
    pub enable_fast_memops: bool,
    /// call wa2x_{data,elem}_drop on {data,elem}.drop
    #[arg(long)]
    pub enable_dropcall: bool,
    /// vmctx don't have dropmaps
    #[arg(long)]
    pub disable_dropmaps: bool,
    /// set volatile on every memory load instruction
    // https://github.com/bytecodealliance/wasm-micro-runtime/issues/2773
    #[arg(long)]
    pub enable_volatile_load: bool,
    /// Nan canonicalization mode
    #[arg(long, value_enum, default_value_t)]
    pub nan_canon_mode: NanCanonMode,
    /// Disable tail call optimization
    #[arg(long)]
    pub disable_tail_call: bool,
    /// Generate the number of NOPs before the function entry
    /// only supported on i386/x86-64/aarch64{,be}/loongarch{32,64}/riscv{32,64}/ppc{,64}-linux targets as of LLVM 19.
    /// On i386/x86-64, it specifies the bytes of NOPs. On other RISC architectures, it specifies the number of NOPs.
    #[arg(long)]
    pub patchable_function_entry: Option<u8>,
    /// Generate the number of NOPs after the function entry
    /// only supported on i386/x86-64/aarch64{,be}/loongarch{32,64}/riscv{32,64}/ppc{,64}-linux targets as of LLVM 19.
    /// On i386/x86-64, it specifies the bytes of NOPs. On other RISC architectures, it specifies the number of NOPs.
    #[arg(long)]
    pub patchable_function_prefix: Option<u8>,
    /// Enable LLVM XRay instrumentation support
    #[arg(long)]
    pub enable_xray: bool,
    /// enable reference types support
    /// include ref.func, table.get
    #[arg(long)]
    pub enable_funcref: bool,
    /// disable native memory.init and table.init
    #[arg(long)]
    pub disable_native_init: bool,
}

#[derive(Debug, Clone)]
pub struct ParsedCodeGenOptions {
    /// target architecture
    pub arch: Architecture,
    /// target features
    pub features: String,
    pub force_linkage: Option<Linkage>,
    pub vmctx_mode: VMContextMode,
    pub memory_mode: MemoryMode,
    pub pointer_width: PointerWidth,
    pub disable_check_divided_by_zero: bool,
    pub softmmu_pte_size: PointerWidth,
    pub enable_fastfp: bool,
    pub enable_simd_strict_align: bool,
    pub enable_fast_memops: bool,
    pub enable_dropcall: bool,
    pub disable_dropmaps: bool,
    pub enable_volatile_load: bool,
    pub nan_canon_mode: NanCanonMode,
    pub disable_tail_call: bool,
    pub patchable_function_entry: Option<u8>,
    pub patchable_function_prefix: Option<u8>,
    pub enable_xray: bool,
    pub enable_funcref: bool,
    pub disable_native_init: bool,
}

impl ParsedCodeGenOptions {
    pub fn is_x86(&self) -> bool {
        matches!(
            self.arch,
            Architecture::I386 | Architecture::X86_64 | Architecture::X86_64_X32
        )
    }

    pub fn is_riscv(&self) -> bool {
        matches!(self.arch, Architecture::Riscv32 | Architecture::Riscv64)
    }

    pub fn is_arm32(&self) -> bool {
        self.arch == Architecture::Arm
    }

    pub fn is_aarch64(&self) -> bool {
        matches!(
            self.arch,
            Architecture::Aarch64 | Architecture::Aarch64_Ilp32
        )
    }

    pub fn has_minmax_intrinsic(&self, is_f32: bool) -> bool {
        let rv_feature = if is_f32 { "f" } else { "d" };
        matches!(
            self.arch,
            Architecture::Aarch64
                | Architecture::X86_64
                | Architecture::Arm
                | Architecture::PowerPc64
        ) || self.is_riscv() && self.has_feature(rv_feature)
    }

    pub fn has_feature(&self, feature: &str) -> bool {
        let feature = format!("+{feature}");
        self.features.contains(&feature)
    }
}

impl From<ParsedCodeGenOptions> for CodeGenOptions {
    fn from(value: ParsedCodeGenOptions) -> Self {
        Self {
            force_linkage: value.force_linkage,
            vmctx_mode: value.vmctx_mode,
            bound_check: value.memory_mode,
            disable_check_divided_by_zero: value.disable_check_divided_by_zero,
            softmmu_use_32bit_pte: value.softmmu_pte_size == PointerWidth::Bit32,
            enable_fastfp: value.enable_fastfp,
            enable_simd_strict_align: value.enable_simd_strict_align,
            enable_fast_memops: value.enable_fast_memops,
            enable_dropcall: value.enable_dropcall,
            disable_dropmaps: value.disable_dropmaps,
            enable_volatile_load: value.enable_volatile_load,
            nan_canon_mode: value.nan_canon_mode,
            disable_tail_call: value.disable_tail_call,
            patchable_function_entry: value.patchable_function_entry,
            patchable_function_prefix: value.patchable_function_prefix,
            enable_xray: value.enable_xray,
            enable_funcref: value.enable_funcref,
            disable_native_init: value.disable_native_init,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum OptimizationOption {
    O0,
    O1,
    O2,
    O3,
    #[default]
    Os,
    Oz,
}

impl ValueEnum for OptimizationOption {
    fn value_variants<'a>() -> &'a [Self] {
        use OptimizationOption::*;
        &[O0, O1, O2, O3, Os, Oz]
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        use OptimizationOption::*;
        let val = match self {
            O0 => PossibleValue::new("0").help("no optimizations"),
            O1 => PossibleValue::new("1").help("basic optimizations"),
            O2 => PossibleValue::new("2").help("more optimizations"),
            O3 => PossibleValue::new("3").help("all optimizations"),
            Os => PossibleValue::new("s").help("optimize for binary size"),
            Oz => PossibleValue::new("z")
                .help("optimize for binary size, but also turn off loop vectorization"),
        };
        Some(val)
    }
}

impl Display for OptimizationOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        use OptimizationOption::*;
        let val = match self {
            O0 => "O0",
            O1 => "O1",
            O2 => "O2",
            O3 => "O3",
            Os => "Os",
            Oz => "Oz",
        };
        f.write_str(val)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Linkage {
    /// linked using PLT generated by linker + GOT in ELF section
    GOT,
    /// linked using PLT generated by AOT compiler + Address in VMCTX
    Address,
    /// linked using PLT generated by AOT compiler + Address in VMCTX
    /// This linkage will load new vmctx from FuncRef (and switch back if
    /// needed)
    FuncRef,
}

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum VMContextMode {
    /// pass the address to vmctx struct as first parameter of functions
    #[default]
    FirstParam,
    /// use thread local pointer register as address to vmctx struct
    ///
    /// On x86_64, the register is `fs`, the CPU need FSGSBASE feature to
    /// write fs register on user mode.
    /// Intel Ivybridge (3rd gen Core-I series), Goldmont(Apollo Lake), AMD Steamroller, Zen and later support it.
    ///
    /// It also need kernel support to allow this instruction, otherwise it will cause a #UD exception.
    /// See https://www.kernel.org/doc/html/v6.10/arch/x86/x86_64/fsgs.html#fsgsbase-instructions-enablement
    /// The upstream kernel suport it since 5.9, Linux 5.4 and 4.9 don't support it.
    /// See https://github.com/gregkh/linux/commit/4da9f3302615f4191814f826054846bf843e24fa
    ///
    /// See also https://www.intel.com/content/www/us/en/developer/articles/technical/software-security-guidance/best-practices/guidance-enabling-fsgsbase.html
    ///
    /// On AArch64, the register is `tpidr_el0`, EL0 Read/Write Software Thread ID Register
    /// See https://developer.arm.com/documentation/ddi0595/2021-06/AArch64-Registers/TPIDR-EL0--EL0-Read-Write-Software-Thread-ID-Register
    /// It should be supported on all AArch64 CPUs and kernels.
    ///
    /// On Arm32, the register is `TPIDRURW`, User Read/Write Thread ID Register
    /// See https://developer.arm.com/documentation/ddi0406/c/System-Level-Architecture/System-Control-Registers-in-a-VMSA-implementation/VMSA-System-control-registers-descriptions--in-register-order/TPIDRURW--User-Read-Write-Thread-ID-Register--VMSA?lang=en
    /// It need ARMv6k and later CPU, but we don't have ARMv6k hardware to test it.
    /// All ARMv7a CPU should support it.
    ///
    /// This commit in Linux 3.11 is needed to support run it on Arm32 kernel
    /// https://github.com/gregkh/linux/commit/a4780adeefd042482f624f5e0d577bf9cdcbb760
    /// This commit in Linux 4.2 is needed to support run Arm32 code on AArch64 kernel
    /// https://github.com/gregkh/linux/commit/d00a3810c16207d2541b7796a73cca5a24ea3742
    ///
    /// On RISC-V, the register is `tp`, the thread pointer register, also known as x4 register
    // LLVM Features
    // X86: +fsgsbase
    // Arm: +read-tp-tpidrurw
    // GCC docs:-mtp=name Specify the access model for the thread local storage pointer.
    // The model ‘soft’ generates calls to __aeabi_read_tp. Other accepted models are ‘tpidrurw’,
    // ‘tpidruro’ and ‘tpidrprw’ which fetch the thread pointer from the corresponding system register directly
    // (supported from the arm6k architecture and later). These system registers are accessed through the CP15
    // co-processor interface and the argument ‘cp15’ is also accepted as a convenience alias of ‘tpidruro’.
    //  The argument ‘auto’ uses the best available method for the selected processor. The default setting is ‘auto’.
    //
    ThreadLocal,
    /// use global pointer register as address to vmctx struct
    GlobalPointer,
}

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum MemoryMode {
    /// no bound check code is generated
    #[default]
    Hardware,
    /// check using conditional branch
    Branch,
    /// check using SoftMMU
    SoftMMU,
}

#[derive(Debug, PartialEq, Eq, ValueEnum, Clone, Copy, Default)]
pub enum NanCanonMode {
    /// no canonicalization
    No,
    /// the MSB of the payload is set to 1 (quiet NaN in IEEE float 2008)
    #[default]
    MSB,
    /// set the bits of payload except MSB to 0
    /// for float32, the value is 0x7fc00000
    /// for float64, the value is 0x7ff8000000000000
    Full,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PointerWidth {
    Bit32,
    Bit64,
}

impl PointerWidth {
    pub fn size(self) -> u32 {
        self.align()
    }

    pub fn align(self) -> u32 {
        match self {
            Self::Bit32 => 4,
            Self::Bit64 => 8,
        }
    }

    pub fn funcref_size(self) -> u32 {
        match self {
            Self::Bit32 => 4 * 4,
            Self::Bit64 => 8 * 4,
        }
    }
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
        // aarch64, arm64, x86_64, loongarch64, mips64, powerpc64, riscv64, sparc64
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
    pub opt_level: OptimizationOption,
    pub tm: TargetMachine,
    pub opt: ParsedCodeGenOptions,
    pub triple: TargetTriple,
    pub format: Format,
    pub os: EnvOs,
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
        let triple_string = triple.as_str().to_string_lossy();
        let arch = if triple_string.starts_with("x86_64") {
            Architecture::X86_64
        } else if triple_string.starts_with("riscv32") {
            Architecture::Riscv32
        } else if triple_string.starts_with("riscv64") {
            Architecture::Riscv64
        } else if triple_string.starts_with("loongarch64") {
            Architecture::LoongArch64
        } else if triple_string.starts_with("aarch64") || triple_string.starts_with("arm64") {
            Architecture::Aarch64
        } else if triple_string.starts_with("arm") || triple_string.starts_with("thumb") {
            Architecture::Arm
        } else if triple_string.starts_with("i") && triple_string.contains("86") {
            Architecture::I386
        } else {
            todo!("Unknown triple: {}", triple) // mips, power, sparc
        };
        let features = compile_opt.features.unwrap_or_else(|| {
            if compile_opt.cpu.is_none() && compile_opt.target.is_none() {
                utils::get_host_cpu_features()
            } else if arch == Architecture::X86_64 || arch == Architecture::X86_64_X32 {
                format!("+cx8,+fxsr,+cmov,+sse,+sse2,+64bit,+sahf,+popcnt,+crc32,+sse3,+sse4.1,+ssse3,+sse4.2,+cx16")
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
        log::debug!("Target triple: {}", triple_string);
        log::debug!("Target CPU: {}", cpu);
        log::debug!("Target features: {}", features);
        let target = Target::from_triple(&triple).map_err(|e| eyre!("{}", e.to_string()))?;
        let level = match compile_opt.level {
            OptimizationOption::O0 => OptimizationLevel::None,
            OptimizationOption::O1 => OptimizationLevel::Less,
            OptimizationOption::O3 => OptimizationLevel::Aggressive,
            _ => OptimizationLevel::Default,
        };
        let reloc_mode = inkwell::targets::RelocMode::PIC;
        let code_model = inkwell::targets::CodeModel::Small;
        let tm = target
            .create_target_machine(&triple, &cpu, &features, level, reloc_mode, code_model)
            .context("can't create target machine")?;
        let ldflags = if let Some(flags) = compile_opt.ldflags {
            flags.split_whitespace().map(ToOwned::to_owned).collect()
        } else {
            Vec::new()
        };
        let pointer_width = PointerWidth::from(&triple);
        let disable_check_divided_by_zero = if triple_string.contains("x86") {
            codegen_opt.disable_check_divided_by_zero
        } else {
            false
        };
        let enable_volatile_load = if codegen_opt.bound_check != MemoryMode::Branch {
            codegen_opt.enable_volatile_load
        } else {
            false
        };
        let softmmu_pte_size =
            if pointer_width == PointerWidth::Bit32 || codegen_opt.softmmu_use_32bit_pte {
                PointerWidth::Bit32
            } else {
                PointerWidth::Bit64
            };
        let force_linkage = if codegen_opt.enable_funcref {
            if !codegen_opt
                .force_linkage
                .is_none_or(|l| l == Linkage::FuncRef)
            {
                bail!("enable_funcref must use FuncRef linkage")
            }
            Some(Linkage::FuncRef)
        } else {
            codegen_opt.force_linkage
        };
        let opt = ParsedCodeGenOptions {
            arch,
            features,
            force_linkage: codegen_opt.force_linkage,
            vmctx_mode: codegen_opt.vmctx_mode,
            memory_mode: codegen_opt.bound_check,
            pointer_width,
            disable_check_divided_by_zero,
            softmmu_pte_size,
            enable_fastfp: codegen_opt.enable_fastfp,
            enable_simd_strict_align: codegen_opt.enable_simd_strict_align,
            enable_fast_memops: codegen_opt.enable_fast_memops,
            enable_dropcall: codegen_opt.enable_dropcall,
            disable_dropmaps: codegen_opt.disable_dropmaps,
            enable_volatile_load,
            nan_canon_mode: codegen_opt.nan_canon_mode,
            disable_tail_call: codegen_opt.disable_tail_call,
            patchable_function_entry: codegen_opt.patchable_function_entry,
            patchable_function_prefix: codegen_opt.patchable_function_prefix,
            enable_xray: codegen_opt.enable_xray,
            enable_funcref: codegen_opt.enable_funcref,
            disable_native_init: codegen_opt.disable_native_init,
        };
        if opt.pointer_width == PointerWidth::Bit32 && opt.memory_mode == MemoryMode::Hardware {
            bail!("32bit CPU don't support hardware bround check")
        }
        if opt.vmctx_mode == VMContextMode::ThreadLocal
            && !(opt.is_aarch64()
                || opt.is_riscv()
                || (opt.arch == Architecture::X86_64 && os == EnvOs::Linux))
        {
            bail!("Only x86_64 Linux, AArch64 Linux or RISC-V support thread local mode")
        }
        if opt.enable_xray
            && (opt.patchable_function_entry.is_some() || opt.patchable_function_prefix.is_some())
        {
            bail!("XRay and patchable function is imcompatible")
        }
        Ok(Self {
            opt_level: compile_opt.level,
            tm,
            opt,
            triple,
            format: compile_opt.format,
            os,
            tmpdir: compile_opt.tmpdir,
            linker: compile_opt.linker,
            ldflags,
        })
    }

    pub fn init() {
        static INITIALIZED: OnceLock<()> = OnceLock::new();
        INITIALIZED.get_or_init(|| {
            let config = inkwell::targets::InitializationConfig::default();
            #[cfg(feature = "target-x86")]
            inkwell::targets::Target::initialize_x86(&config);
            #[cfg(feature = "target-arm")]
            inkwell::targets::Target::initialize_arm(&config);
            #[cfg(feature = "target-aarch64")]
            inkwell::targets::Target::initialize_aarch64(&config);
            #[cfg(feature = "target-loongarch")]
            inkwell::targets::Target::initialize_loongarch(&config);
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
            let mut ctx = CoreWasmContext::new(llvm_ctx, opt, module_name);
            ctx.parse_core_wasm_bytes(buf)?;
            ctx.finish()
        } else {
            bail!("Unknown input file");
        }
    }

    pub fn compile(&self, input: &Path, mut output: PathBuf) -> Result<()> {
        let ctx = inkwell::context::Context::create();
        log::debug!("Read {:?}", input);
        let mut buf = std::fs::read(input)?;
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
        if !(self.opt_level == OptimizationOption::O0 && self.format == Format::LL) {
            self.run_on(&module)?;
        }
        self.output_module(&module, &metadata, &output)?;
        Ok(())
    }

    pub fn create_metadata_object(&self, metadata: &[u8], path: &Path) -> Result<()> {
        use object::{
            elf,
            write::{Object, Symbol},
            BinaryFormat, FileFlags, SymbolFlags,
        };
        let format = match self.os {
            EnvOs::Apple => BinaryFormat::MachO,
            EnvOs::Windows => BinaryFormat::Coff,
            EnvOs::Linux => BinaryFormat::Elf,
        };
        let mut obj = Object::new(format, self.opt.arch, object::Endianness::Little);
        if self.opt.is_riscv() {
            // Note: https://github.com/riscv-non-isa/riscv-elf-psabi-doc/blob/v1.0/riscv-elf.adoc#elf-object-files
            let mut e_flags = 0;
            if self.opt.features.contains("+c") {
                e_flags |= elf::EF_RISCV_RVC;
            }
            if self.opt.features.contains("+d") {
                e_flags |= elf::EF_RISCV_FLOAT_ABI_DOUBLE
            } else if self.opt.features.contains("+f") {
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
        let options = PassBuilderOptions::create();
        options.set_verify_each(true);
        let passes = format!("default<{}>", self.opt_level);
        if let Err(e) = module.run_passes(&passes, &self.tm, options) {
            bail!(
                "LLVM opt error: {}\nmodule:{}\n",
                e.to_string(),
                module.to_string()
            )
        }
        self.sanitize(module)?;
        Ok(())
    }

    fn sanitize(&self, module: &Module<'_>) -> Result<()> {
        let nounwind = Attribute::get_named_enum_kind_id("nounwind");
        for func in module.get_functions() {
            func.remove_enum_attribute(AttributeLoc::Function, nounwind)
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
