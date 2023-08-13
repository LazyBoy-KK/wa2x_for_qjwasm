use crate::{module::Module, Engine};
use std::{path::Path, ptr::NonNull, ffi::c_void, sync::Arc};
use color_eyre::{Result, eyre::bail, eyre::anyhow};
use wasmparser::ExternalKind;

use super::{ModuleInner, ExecutionEnginePtr};
use wasm_llvm::inkwell;

impl Module {
    // accept wasm
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        let llvm_ctx = inkwell::context::Context::create();
        let (module, metadata) = wasm_llvm::CodeGenContext::parse_raw(&llvm_ctx, "jit_module".to_string(), binary.as_ref())?;
        let metadata_slice = unsafe {
            let (ptr, len, _) = metadata.into_raw_parts();
            std::slice::from_raw_parts(ptr, len)
        };
        let mut metadata = Module::from_wasm_metadata_bytes(engine, metadata_slice)?;
        let execution_engine = module.create_jit_execution_engine(inkwell::OptimizationLevel::Default).
            map_err(|e| anyhow!("{}", e.to_string()))?;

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
                let func_addr = unsafe { std::mem::transmute(func_addr) };
                log::trace!("Internal func{} resolve to {:0x?}", func_index, func_addr);
                funcs.addr = Some(NonNull::new(func_addr).unwrap());
            } else {
                bail!("Internal func{} can't resolve", func_index);
            }
        }
        metadata.offsets.fill_offset();
        Ok(
            Module {
                inner: Arc::new(ModuleInner {
                    engine: engine.clone(),
                    metadata,
                    library: super::Library::ExecutionEngine(ExecutionEnginePtr::new(execution_engine)),
                })
            }
        )
    }

    // available with jit
    pub fn serialize(&self, path: impl AsRef<Path>) -> Result<()> {
        todo!()
    }
}
