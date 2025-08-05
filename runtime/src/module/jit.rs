// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2023 胡昀霏.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{ffi::c_void, mem::ManuallyDrop, path::Path, ptr::NonNull, sync::Arc};

use alloc::{borrow::ToOwned, string::ToString};
use wasm_llvm::{
    inkwell::{self, passes::{PassBuilderOptions, PassManager}},
    llvm_sys, CodeGenContext,
};

use super::{parse::LibraryLoader, *};
use crate::{module::Module, Engine, Error, ExternalKind, Result};
pub struct JITLibrary {
    _llvm_ctx: inkwell::context::Context,
    module: *mut llvm_sys::LLVMModule,
    execution_engine: ManuallyDrop<inkwell::execution_engine::ExecutionEngine<'static>>,
    code_gen_ctx: CodeGenContext,
    metadata: Vec<u8>,
}

#[cfg(all(
    not(feature = "target-x86"),
    any(target_arch = "x86_64", target_arch = "x86")
))]
compile_error!("You need enable `target-x86` to use JIT compiler");
#[cfg(all(not(feature = "target-arm"), target_arch = "arm"))]
compile_error!("You need enable `target-arm` to use JIT compiler");
#[cfg(all(not(feature = "target-aarch64"), target_arch = "aarch64"))]
compile_error!("You need enable `target-aarch64` to use JIT compiler");
#[cfg(all(
    not(feature = "target-riscv"),
    any(target_arch = "riscv32", target_arch = "riscv64")
))]
compile_error!("You need enable `target-riscv` to use JIT compiler");

// don't mix use libgcc_s and libunwind, otherwise unwind based exception handling won't work.

impl LibraryLoader for JITLibrary {
    fn get_sym(&self, symbol: &str) -> Result<NonNull<c_void>> {
        let sym = self
            .execution_engine
            .get_function_address(symbol)
            .map_err(|e| Error::JITError { msg: e.to_string() })?;
        let sym = sym as *mut c_void;
        Ok(NonNull::new(sym).unwrap())
    }

    fn get_metadata(&self) -> Result<&'static [u8]> {
        Ok(unsafe { std::mem::transmute(self.metadata.as_slice()) })
    }
}

impl Drop for JITLibrary {
    fn drop(&mut self) {
        unsafe {
            ManuallyDrop::drop(&mut self.execution_engine);
            llvm_sys::core::LLVMDisposeModule(self.module);
        }
    }
}

impl Into<wasm_llvm::Linkage> for ImportFuncLinkage {
    fn into(self) -> wasm_llvm::Linkage {
        match self {
            ImportFuncLinkage::Address => wasm_llvm::Linkage::Address,
            ImportFuncLinkage::FuncRef => wasm_llvm::Linkage::FuncRef,
            #[cfg(feature = "plt_import")]
            ImportFuncLinkage::GOT => wasm_llvm::Linkage::GOT,
        }
    }
}

impl Module {
    // accept wasm
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        let library = Library::JITLibrary(
            Self::load_jit_library(engine, binary)
                .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?,
        );
        Self::load_from_library(engine, library)
    }

    // accept wasm
    pub(crate) fn load_jit_library(
        engine: &Engine,
        binary: impl AsRef<[u8]>,
    ) -> std::result::Result<JITLibrary, wasm_llvm::Error> {
        inkwell::execution_engine::ExecutionEngine::link_in_mc_jit();
        wasm_llvm::CodeGenContext::init();
        let llvm_ctx = inkwell::context::Context::create();
        let mut opt = wasm_llvm::CodeGenOptions::default();
        // let mut opt = wasm_llvm::ParsedCodeGenOptions::default();
        if let Some(linkage) = engine.config().force_linkage {
            opt.force_linkage = Some(linkage.into());
        }
        let mut compile_opt = wasm_llvm::CompileOptions::default();
        #[cfg(all(target_os = "android", target_arch = "aarch64"))]
        {
            compile_opt.features = Some(String::from("+fp-armv8,+lse,+neon"));
        }
        #[cfg(target_pointer_width = "32")]
        {
            opt.pointer_width = wasm_llvm::PointerWidth::Bit32;
            opt.pointer_width = wasm_llvm::MemoryMode::SoftMMU;
        }
        let code_gen_ctx = wasm_llvm::CodeGenContext::new(
            compile_opt,
            opt.clone().into(),
        )?;
        // let opt = opt.into();
        let (module, metadata) = wasm_llvm::CodeGenContext::parse_raw(
            unsafe { std::mem::transmute(&llvm_ctx) },
            code_gen_ctx.opt.clone(),
            "jit_module".to_string(),
            binary.as_ref(),
        )?;
        if let Err(e) = module.verify() {
            return Err(wasm_llvm::Error::msg(e.to_string()));
        }
        let options = PassBuilderOptions::create();
        options.set_verify_each(true);
        let passes = "default<O2>";
        module
            .run_passes(passes, &code_gen_ctx.tm, options)
            .map_err(|e| wasm_llvm::Error::msg(e.to_string()))?;
        let execution_engine = module
            .create_jit_execution_engine(inkwell::OptimizationLevel::Default)
            .map_err(|e| wasm_llvm::Error::msg(e.to_string()));

        Ok(JITLibrary {
            _llvm_ctx: llvm_ctx,
            module: module.into_raw(),
            execution_engine: ManuallyDrop::new(unsafe { std::mem::transmute(execution_engine) }),
            code_gen_ctx,
            metadata,
        })
    }

    // available with jit
    pub fn serialize(&self, path: impl AsRef<Path>) -> Result<()> {
        match &self.inner.library {
            Library::JITLibrary(lib) => {
                let module = unsafe { inkwell::module::Module::new(lib.module) };
                let mut output = path.as_ref().to_path_buf();
                output.set_extension(std::env::consts::DLL_EXTENSION);
                lib.code_gen_ctx
                    .output_module(&module, &lib.metadata, &output)
                    .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;
                Ok(())
            }
            _ => Err(Box::new(Error::JITError {
                msg: "Module created from aot file can't be seralized again".to_owned(),
            })),
        }
    }
}
