use std::{
    ffi::{c_void, OsStr},
    path::Path,
    ptr::NonNull,
    sync::Arc,
};

use crate::{
    engine::{Config, Engine},
    module::*,
};
#[cfg(unix)]
use libloading::os::unix::Library;
#[cfg(windows)]
use libloading::os::windows::Library;

pub(crate) type AOTLibrary = Library;

use color_eyre::{
    eyre::{bail, ensure},
    Result,
};
use wasmparser::{Parser, Payload};
const METADATA_SYMBOL_NAME: &[u8] = b"__wasm";
const WASM_MAGIC: u32 = u32::from_le_bytes([b'\0', b'a', b's', b'm']);
const ELF_MAGIC: u32 = u32::from_le_bytes([0x7fu8, b'E', b'L', b'F']);
const MACHO_MAGIC: u32 = 0xfeedfacf;
const PE_MAGIC: u16 = u16::from_le_bytes([b'M', b'Z']);

#[cfg(all(feature = "jit", feature = "external_aot"))]
compile_error!("feature \"jit\" and \"external_aot\" can't be both enabled for this crate.");

impl Module {
    // accept wasm and wat(optional)
    #[cfg(feature = "jit")]
    pub fn new(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        let bytes = bytes.as_ref();
        let is_wasm = bytes.len() >= 4
            && u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) == WASM_MAGIC;
        if is_wasm {
            return Self::from_binary(engine, bytes);
        }
        #[cfg(feature = "wat")]
        {
            if let Ok(wat) = core::str::from_utf8(bytes) {
                return Self::from_wat(engine, wat);
            }
        }
        bail!("Invalid input")
    }

    // accept wasm and wat file(optional)
    #[cfg(all(feature = "jit", feature = "std"))]
    pub fn from_file(engine: &Engine, file: impl AsRef<Path>) -> Result<Module> {
        Self::new(engine, std::fs::read(file)?)
    }

    // accept wasm file
    #[cfg(all(feature = "jit", feature = "std"))]
    pub fn from_binary_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_binary(engine, std::fs::read(path)?)
    }

    // accept wat
    #[cfg(all(feature = "wat", any(feature = "jit", feature = "external_aot")))]
    pub fn from_wat(engine: &Engine, wat: &str) -> Result<Module> {
        Self::from_binary(engine, wat::parse_str(wat)?)
    }

    // accept wat file
    #[cfg(all(feature = "wat", feature = "jit", feature = "std"))]
    pub fn from_wat_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_binary(engine, wat::parse_file(path)?)
    }

    // accept wasm and wat(optional), depend on aot compiler
    #[cfg(all(not(feature = "jit"), feature = "external_aot"))]
    pub fn new(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        let tmpdir = tempfile::tempdir_in(&engine.config().cache)?;
        let wasm_path = tmpdir.path().join("module.wasm");
        std::fs::write(&wasm_path, bytes)?;
        Self::from_file(engine, wasm_path)
    }

    // accept wasm and wat file(optional), depend on aot compiler
    #[cfg(all(not(feature = "jit"), feature = "external_aot", feature = "std"))]
    pub fn from_file(engine: &Engine, file: impl AsRef<Path>) -> Result<Module> {
        let mut cmd = std::process::Command::new(&engine.config().aot_compiler);
        let mut output_path = file.as_ref().to_path_buf();
        output_path.set_extension(std::env::consts::DLL_EXTENSION);
        cmd.arg(file.as_ref()).arg("-o").arg(&output_path);
        let output = cmd.output();
        match output {
            Err(e) => {
                bail!("Spawn external aot compiler failed: {}", e)
            }
            Ok(output) => {
                if !output.status.success() {
                    bail!(
                        "Compile using external aot compiler failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
            }
        }
        // Safety: this file is compiled by aot compiler and safe to load
        unsafe { Self::from_aot_file(engine, &output_path) }
    }

    // accept wasm
    #[cfg(all(not(feature = "jit"), feature = "external_aot"))]
    pub fn from_binary(engine: &Engine, binary: impl AsRef<[u8]>) -> Result<Module> {
        Self::new(engine, binary)
    }

    // accept wasm file
    #[cfg(all(not(feature = "jit"), feature = "external_aot", feature = "std"))]
    pub fn from_binary_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_file(engine, path)
    }

    // accept wat file
    #[cfg(all(feature = "jit", feature = "std"))]
    pub fn from_wat_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_file(engine, path)
    }

    // accept wasm(optional)/wat(optional)/aot
    #[cfg(feature = "std")]
    pub unsafe fn from_trusted_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        use std::{
            fs::File,
            io::{Read, Seek, SeekFrom},
        };

        let mut file = File::open(&path)?;
        let mut header = [0u8; 4];
        file.read_exact(&mut header)?;
        let is_aot = if cfg!(windows) {
            u16::from_le_bytes([header[0], header[1]]) == PE_MAGIC
        } else if cfg!(target_vendor = "apple") {
            u32::from_le_bytes([header[0], header[1], header[2], header[3]]) == MACHO_MAGIC
        } else {
            u32::from_le_bytes([header[0], header[1], header[2], header[3]]) == ELF_MAGIC
        };
        if is_aot {
            drop(file);
            return Self::from_aot_file(engine, path);
        }
        let is_wasm =
            u32::from_le_bytes([header[0], header[1], header[2], header[3]]) == WASM_MAGIC;
        let is_wat = header.as_ascii().is_some();
        if is_wasm | is_wat {
            #[cfg(feature = "external_aot")]
            {
                drop(file);
                return Self::from_file(engine, path);
            }
            #[cfg(feature = "jit")]
            {
                file.seek(SeekFrom::Start(0));
                let mut buf = vec![];
                file.read_to_end(buf)?;
                if is_wasm {
                    return Self::from_binary(engine, &buf);
                } else {
                    return Self::from_wat(engine, &buf);
                }
            }
            #[cfg(not(any(feature = "external_aot", feature = "jit")))]
            {
                bail!("this runtime don't enable jit or aot support")
            }
        }
        bail!("Invalid file")
    }

    // accept aot file only
    #[cfg(feature = "std")]
    pub unsafe fn from_aot_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        let lib = Self::load_library(path.as_ref())?;
        let metadata = unsafe {
            let section_ptr = lib.get::<*const u32>(METADATA_SYMBOL_NAME)?;
            let length_ptr = *section_ptr;
            let meta_ptr = length_ptr.offset(1);
            let magic = *meta_ptr;
            if magic != WASM_MAGIC {
                bail!("Bad magic for wasm in metadata")
            }
            std::slice::from_raw_parts(meta_ptr as *const u8, *length_ptr as usize)
        };
        let mut metadata = Self::from_wasm_metadata_bytes(engine, metadata)?;
        for import in &mut metadata.imports {
            if import.ty == wasmparser::ExternalKind::Func {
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
                    log::warn!(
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
            if let Ok(func_addr) = unsafe { lib.get::<*mut c_void>(name.as_bytes()) } {
                log::trace!("Internal func{} resolve to {:0x?}", func_index, *func_addr);
                funcs.addr = Some(NonNull::new(*func_addr).unwrap());
            } else {
                log::warn!("Internal func{} can't resolve", func_index);
            }
        }
        metadata.offsets.fill_offset();
        Ok(Module {
            inner: Arc::new(ModuleInner {
                engine: engine.clone(),
                library: lib,
                metadata,
            }),
        })
    }

    // accept wasm only
    pub fn validate(engine: &Engine, binary: &[u8]) -> Result<()> {
        wasmparser::validate(binary)?;
        Ok(())
    }

    #[cfg(all(unix, feature = "std"))]
    pub(crate) fn load_library(path: impl AsRef<OsStr>) -> Result<Library> {
        use libloading::os::unix::{RTLD_LOCAL, RTLD_NOW};
        let lib = unsafe { Library::open(Some(path), RTLD_NOW | RTLD_LOCAL) }?;
        Ok(lib)
    }

    #[cfg(all(windows, feature = "std"))]
    pub(crate) fn load_library(path: impl AsRef<OsStr>) -> Result<Library> {
        let lib = unsafe { Library::new(dylib) }?;
        Ok(lib)
    }

    pub(crate) fn from_wasm_metadata_bytes(
        engine: &Engine,
        bytes: &'static [u8],
    ) -> Result<Metadata> {
        let mut metadata = Metadata::default();
        for payload in Parser::new(0).parse_all(bytes) {
            metadata.parse_section(payload?)?;
        }
        Ok(metadata)
    }

    // NOTE: keep sync with aot compiler
    fn need_indirect_call(module: &str) -> bool {
        module != "wasi_snapshot_preview1"
    }
}

#[test]
fn test_aot() {
    let config = Config::default();
    let engine = Engine::new(config).unwrap();
    let module = unsafe {
        Module::from_aot_file(&engine, "/home/han/Project/runtime/coremark.new.so").unwrap()
    };
    let mut instance = crate::simple::InstanceInner::new(module.clone()).unwrap();
    unsafe { instance.as_mut().start().unwrap() }
}
