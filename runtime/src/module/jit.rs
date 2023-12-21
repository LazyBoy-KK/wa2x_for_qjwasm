// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2023 胡昀霏.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::{ffi::c_void, mem::ManuallyDrop, path::Path, ptr::NonNull, sync::Arc};

use wasm_llvm::inkwell;

use super::{ImportFuncLinkage, Library, ModuleInner};
use crate::{module::Module, Engine, Error, ExternalKind, Result};

pub(crate) struct JITLibrary {
    _llvm_ctx: wasm_llvm::inkwell::context::Context,
    module: *mut wasm_llvm::llvm_sys::LLVMModule,
    _execution_engine: ManuallyDrop<inkwell::execution_engine::ExecutionEngine<'static>>,
    metadata: Vec<u8>,
}

impl Drop for JITLibrary {
    fn drop(&mut self) {
        unsafe {
            ManuallyDrop::drop(&mut self._execution_engine);
            wasm_llvm::llvm_sys::core::LLVMDisposeModule(self.module);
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
        let llvm_ctx = inkwell::context::Context::create();
        let mut opt = wasm_llvm::ParsedCodeGenOptions::default();
        if let Some(linkage) = engine.config().force_linkage {
            opt.force_linkage = Some(linkage.into());
        }
        let (module, metadata_buf) = wasm_llvm::CodeGenContext::parse_raw(
            unsafe { std::mem::transmute(&llvm_ctx) },
            opt,
            "jit_module".to_string(),
            binary.as_ref(),
        )
        .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;
        let metadata_slice = unsafe { std::mem::transmute(metadata_buf.as_slice()) };
        let mut metadata = Module::from_wasm_metadata_bytes(engine, metadata_slice)?;
        let execution_engine = module
            .create_jit_execution_engine(inkwell::OptimizationLevel::Default)
            .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;

        let base = metadata.offsets.import_funcs.len();
        for (i, funcs) in metadata.funcs.iter_mut().enumerate() {
            let func_index = base + i;
            let name = format!("func{}\0", func_index);
            if let Ok(func_addr) = execution_engine.get_function_address(&name) {
                let func_addr = func_addr as *mut c_void;
                funcs.addr = NonNull::new(func_addr).unwrap();
            } else {
                return Err(Box::new(Error::SymbolMissing {
                    symbol: name,
                    msg: "can't resolve internal func",
                }));
            }
        }
        metadata.offsets.fill_offset();
        Ok(Module {
            inner: Arc::new(ModuleInner {
                engine: engine.clone(),
                metadata,
                library: super::Library::JITLibrary(JITLibrary {
                    _llvm_ctx: llvm_ctx,
                    module: module.as_mut_ptr(),
                    _execution_engine: ManuallyDrop::new(unsafe {
                        std::mem::transmute(execution_engine)
                    }),
                    metadata: metadata_buf,
                }),
            }),
        })
    }

    // available with jit
    pub fn serialize(&self, path: impl AsRef<Path>) -> Result<()> {
        match &self.inner.library {
            Library::AOTLibrary(_) => Err(Box::new(Error::JITError {
                msg: "Module created from aot file can't be seralized again".to_owned(),
            })),
            Library::JITLibrary(lib) => {
                let module = inkwell::module::Module::try_from(lib.module)
                    .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;
                let mut opt = wasm_llvm::CodeGenOptions::default();
                if let Some(linkage) = self.engine().config().force_linkage {
                    opt.force_linkage = Some(linkage.into());
                }
                let code_gen_ctx =
                    wasm_llvm::CodeGenContext::new(wasm_llvm::CompileOptions::default(), opt)
                        .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;
                code_gen_ctx
                    .run_on(&module)
                    .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;
                let mut output = path.as_ref().to_path_buf();
                output.set_extension(std::env::consts::DLL_EXTENSION);
                code_gen_ctx
                    .output_module(&module, &lib.metadata, &output)
                    .map_err(|e| Box::new(Error::JITError { msg: e.to_string() }))?;
                Ok(())
            }
        }
    }
}
