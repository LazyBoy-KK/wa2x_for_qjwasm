use std::path::Path;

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

use crate::utils;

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

pub enum EnvOs {
    Unix,
    Windows,
    Apple,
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

pub struct CodeGenContext<'ctx> {
    pub pm: PassManager<Module<'ctx>>,
    pub tm: TargetMachine,
    pub triple: TargetTriple,
    pub format: Format,
}

impl<'ctx> CodeGenContext<'ctx> {
    pub fn new(opt: CompileOptions) -> Result<Self> {
        let pm = PassManager::create(());
        let triple = if let Some(t) = &opt.target {
            TargetTriple::create(t)
        } else {
            utils::get_default_target_triple()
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
        let pmb = PassManagerBuilder::create();
        pmb.set_optimization_level(level);
        pmb.populate_module_pass_manager(&pm);
        Ok(Self {
            pm,
            tm,
            triple,
            format: opt.format,
        })
    }

    pub fn run_on(&self, module: &Module<'ctx>, path: &Path) -> Result<()> {
        self.pm.run_on(module);
        if let Err(e) = module.verify() {
            module
                .print_to_file(path)
                .map_err(|e| eyre!(e.to_string()))?;
            bail!("LLVM Module verfiy error: {}", e.to_string())
        }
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
                todo!()
            }
            Format::Exe => {
                todo!()
            }
        }
        Ok(())
    }
}
