use crate::{module::Module, Engine};
use color_eyre::{eyre::anyhow, eyre::bail, Result};
use std::{ffi::c_void, path::Path, ptr::NonNull, sync::Arc};
use wasmparser::ExternalKind;

use super::ModuleInner;
use wasm_llvm::inkwell;

pub(crate) struct JITLibrary {
    _llvm_ctx: Arc<wasm_llvm::inkwell::context::Context>,
    _execution_engine: inkwell::execution_engine::ExecutionEngine<'static>,
    _metadata: Vec<u8>,
}

impl Module {
    // accept wasm
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        let llvm_ctx = Arc::new(inkwell::context::Context::create());
        let (module, metadata) = wasm_llvm::CodeGenContext::parse_raw(
            &llvm_ctx,
            "jit_module".to_string(),
            binary.as_ref(),
        )?;
        let (metadata_slice, ptr, len) = unsafe {
            let (ptr, len, _) = metadata.into_raw_parts();
            (std::slice::from_raw_parts(ptr, len), ptr, len)
        };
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
                    _llvm_ctx: llvm_ctx.clone(),
                    _execution_engine: unsafe { std::mem::transmute(execution_engine) },
                    _metadata: unsafe { Vec::from_raw_parts(ptr, len, len) },
                }),
            }),
        })
    }

    // available with jit
    pub fn serialize(&self, path: impl AsRef<Path>) -> Result<()> {
        todo!()
    }
}
