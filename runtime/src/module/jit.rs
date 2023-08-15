use crate::{module::Module, Engine};
use color_eyre::{eyre::anyhow, eyre::bail, Result};
use std::{ffi::c_void, mem::ManuallyDrop, path::Path, ptr::NonNull, sync::Arc};
use wasmparser::ExternalKind;

use super::{Library, ModuleInner};
use wasm_llvm::inkwell;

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

impl Module {
    // accept wasm
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        let llvm_ctx = inkwell::context::Context::create();
        let (module, metadata_buf) = wasm_llvm::CodeGenContext::parse_raw(
            unsafe { std::mem::transmute(&llvm_ctx) },
            "jit_module".to_string(),
            binary.as_ref(),
        )?;
        let metadata_slice = unsafe { std::mem::transmute(metadata_buf.as_slice()) };
        let mut metadata = Module::from_wasm_metadata_bytes(engine, metadata_slice)?;
        let execution_engine = module
            .create_jit_execution_engine(inkwell::OptimizationLevel::Default)
            .map_err(|e| anyhow!("{}", e.to_string()))?;

        for import in &mut metadata.imports {
            if import.ty == ExternalKind::Func && !Module::need_indirect_call(import.module) {
                if let Some(addr) = crate::wasi::WASI_SYMBOL_MAP.get(import.name) {
                    log::trace!(
                        "Direct import function {}.{} resolve to {:0x?}",
                        import.module,
                        import.name,
                        *addr
                    );
                    metadata.offsets.import_funcs[import.index as usize].addr =
                        Some(NonNull::new(*addr as *mut c_void).unwrap())
                } else {
                    bail!(
                        "Unknown direct import function: {}.{}",
                        import.module,
                        import.name
                    )
                }
            }
        }

        let base = metadata.offsets.import_funcs.len();
        for (i, funcs) in metadata.funcs.iter_mut().enumerate() {
            let func_index = base + i;
            let name = format!("func{}\0", func_index);
            if let Ok(func_addr) = execution_engine.get_function_address(&name) {
                let func_addr = func_addr as *mut c_void;
                log::trace!("Internal func{} resolve to {:0x?}", func_index, func_addr);
                funcs.addr = Some(NonNull::new(func_addr).unwrap());
            } else {
                bail!("Internal func{} can't resolve", func_index);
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
            Library::AOTLibrary(_) => {
                bail!("Module created from aot file can't be seralized again")
            }
            Library::JITLibrary(lib) => {
                let module = inkwell::module::Module::try_from(lib.module)
                    .map_err(|e| anyhow!("{}", e.to_string()))?;
                let opt = wasm_llvm::CompileOptions::default();
                let code_gen_ctx = wasm_llvm::CodeGenContext::new(opt)?;
                code_gen_ctx.run_on(&module)?;
                let mut output = path.as_ref().to_path_buf();
                let extension = code_gen_ctx
                    .format
                    .extension(wasm_llvm::EnvOs::from(&code_gen_ctx.triple));
                output.set_extension(extension);
                code_gen_ctx.output_module(&module, &lib.metadata, &output)?;
                Ok(())
            }
        }
    }
}
