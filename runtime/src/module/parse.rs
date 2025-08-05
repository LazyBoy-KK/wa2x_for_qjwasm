// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::sync::Arc;
use core::{ffi::c_void, ptr::NonNull};
use std::io::Write;
#[cfg(feature = "std")]
use std::{ffi::OsStr, path::Path};

use wasmparser::Parser;

use crate::{engine::Engine, module::*};
pub(crate) const METADATA_SYMBOL_NAME: &str = "__wasm\0";
const INIT_NAME: &str = "__wa2x_init";
pub(crate) const WASM_MAGIC: u32 = u32::from_le_bytes([b'\0', b'a', b's', b'm']);
pub(crate) const ELF_MAGIC: u32 = u32::from_le_bytes([0x7fu8, b'E', b'L', b'F']);
const MACHO_MAGIC: u32 = 0xfeedfacf;
const PE_MAGIC: u16 = u16::from_le_bytes([b'M', b'Z']);

#[cfg(all(feature = "jit", feature = "external_aot"))]
compile_error!("feature \"jit\" and \"external_aot\" can't be both enabled for this crate.");

pub trait LibraryLoader {
    fn get_sym(&self, symbol: &str) -> Result<NonNull<c_void>>;
    fn get_metadata(&self) -> Result<&'static [u8]> {
        unsafe {
            let length_ptr = self.get_sym(METADATA_SYMBOL_NAME)?.as_ptr().cast::<u32>();
            let meta_ptr = length_ptr.offset(1);
            let magic = meta_ptr.read();
            if magic != WASM_MAGIC {
                return Error::unknown_format();
            }
            let slice =
                std::slice::from_raw_parts(meta_ptr as *const u8, length_ptr.read() as usize);
            Ok(slice)
        }
    }
}

#[cfg(feature = "libloading")]
impl LibraryLoader for AOTLibrary {
    fn get_sym(&self, symbol: &str) -> Result<NonNull<c_void>> {
        let sym = unsafe { self.get::<*mut c_void>(symbol.as_bytes()) }.context(LibloadingSnafu)?;
        Ok(NonNull::new(*sym).unwrap())
    }
}

impl LibraryLoader for Library {
    fn get_sym(&self, symbol: &str) -> Result<NonNull<c_void>> {
        match self {
            #[cfg(feature = "libloading")]
            Library::AOTLibrary(l) => l.get_sym(symbol),
            #[cfg(feature = "jit")]
            Library::JITLibrary(l) => l.get_sym(symbol),
            #[cfg(feature = "elf_loader")]
            Library::ELFLibrary(l) => l.get_sym(symbol),
        }
    }

    fn get_metadata(&self) -> Result<&'static [u8]> {
        match self {
            #[cfg(feature = "libloading")]
            Library::AOTLibrary(l) => l.get_metadata(),
            #[cfg(feature = "jit")]
            Library::JITLibrary(l) => l.get_metadata(),
            #[cfg(feature = "elf_loader")]
            Library::ELFLibrary(l) => l.get_metadata(),
        }
    }
}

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
        Error::unknown_format()
    }

    // accept wasm and wat file(optional)
    #[cfg(all(feature = "jit", feature = "std"))]
    pub fn from_file(engine: &Engine, file: impl AsRef<Path>) -> Result<Module> {
        Self::new(engine, std::fs::read(file).context(IOSnafu)?)
    }

    // accept wasm file
    #[cfg(all(feature = "jit", feature = "std"))]
    pub fn from_binary_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_binary(engine, std::fs::read(path).context(IOSnafu)?)
    }

    // accept wat
    #[cfg(all(feature = "wat", any(feature = "jit", feature = "external_aot")))]
    pub fn from_wat(engine: &Engine, wat: &str) -> Result<Module> {
        Self::from_binary(engine, wat::parse_str(wat).context(WatSnafu)?)
    }

    // accept wat file
    #[cfg(all(feature = "wat", feature = "jit", feature = "std"))]
    pub fn from_wat_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_binary(engine, wat::parse_file(path).context(WatSnafu)?)
    }

    // accept wasm and wat(optional), depend on aot compiler
    #[cfg(all(not(feature = "jit"), feature = "external_aot"))]
    pub fn new(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        let tmpdir = tempfile::tempdir_in(&engine.config().cache).context(IOSnafu)?;
        let wasm_path = tmpdir.path().join("module.wasm");
        std::fs::write(&wasm_path, bytes).context(IOSnafu)?;
        Self::from_file(engine, wasm_path)
    }

    // accept wasm and wat file(optional), depend on aot compiler
    #[cfg(all(not(feature = "jit"), feature = "external_aot"))]
    pub fn from_file(engine: &Engine, file: impl AsRef<Path>) -> Result<Module> {
        let mut cmd = std::process::Command::new(&engine.config().aot_compiler);
        let mut output_path = file.as_ref().to_path_buf();
        output_path.set_extension(std::env::consts::DLL_EXTENSION);
        cmd.arg(file.as_ref()).arg("-o").arg(&output_path);
        if let Some(linkage) = engine.config().force_linkage {
            match linkage {
                ImportFuncLinkage::Address => cmd.arg("--force-linkage=address"),
                ImportFuncLinkage::FuncRef => cmd.arg("--force-linkage=func-ref"),
                #[cfg(feature = "plt_import")]
                ImportFuncLinkage::GOT => cmd.arg("--force-linkage=got"),
            };
        }
        for arg in &engine.config().aot_compiler_args {
            cmd.arg(arg);
        }
        let output = cmd.output().context(IOSnafu)?;
        ensure!(
            output.status.success(),
            AOTSnafu {
                msg: String::from_utf8_lossy(&output.stderr)
            }
        );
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
    #[cfg(all(not(feature = "jit"), feature = "external_aot", feature = "std"))]
    pub fn from_wat_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        Self::from_file(engine, path)
    }

    // accept wasm(optional)/wat(optional)/aot
    #[cfg(all(
        any(
            feature = "jit",
            feature = "external_aot",
            feature = "libloading",
            feature = "elf_loader"
        ),
        feature = "std"
    ))]
    pub unsafe fn from_trusted_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        use std::{fs::File, io::Read};

        let mut file = File::open(&path).context(IOSnafu)?;
        let mut header = [0u8; 4];
        file.read_exact(&mut header).context(IOSnafu)?;

        #[cfg(any(feature = "libloading", feature = "elf_loader"))]
        let is_aot = if cfg!(windows) {
            u16::from_le_bytes([header[0], header[1]]) == PE_MAGIC
        } else if cfg!(target_vendor = "apple") {
            u32::from_le_bytes([header[0], header[1], header[2], header[3]]) == MACHO_MAGIC
        } else {
            u32::from_le_bytes([header[0], header[1], header[2], header[3]]) == ELF_MAGIC
        };
        #[cfg(feature = "libloading")]
        if is_aot {
            drop(file);
            return Self::from_aot_file(engine, path);
        }
        #[cfg(feature = "elf_loader")]
        if is_aot {
            drop(file);
            return Self::from_elf_file(engine, path);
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
                use std::io::{Seek, SeekFrom};
                file.seek(SeekFrom::Start(0)).context(IOSnafu)?;
                let mut buf = vec![];
                file.read_to_end(&mut buf).context(IOSnafu)?;
                if is_wasm {
                    return Self::from_binary(engine, &buf);
                }
                #[cfg(feature = "wat")]
                {
                    if is_wat {
                        if let Ok(wat_str) = std::str::from_utf8(&buf) {
                            return Self::from_wat(engine, &wat_str);
                        }
                    }
                }
            }
        }
        Error::unknown_format()
    }

    // accept aot file only
    #[cfg(feature = "libloading")]
    pub unsafe fn from_aot_file(engine: &Engine, path: impl AsRef<Path>) -> Result<Module> {
        let library = Library::AOTLibrary(Self::load_library(path.as_ref())?);
        Self::load_from_library(engine, library)
    }

    pub fn load_from_library(engine: &Engine, library: Library) -> Result<Module> {
        let mut metadata = Self::from_wasm_metadata_bytes(engine, library.get_metadata()?)?;
        let base = metadata.offsets.import_funcs.len();
        for (i, funcs) in metadata.funcs.iter_mut().enumerate() {
            let func_index = base + i;
            let name = format!("func{}\0", func_index);
            if let Ok(func_addr) = library.get_sym(&name) {
                funcs.addr = func_addr;
            } else {
                return Err(Box::new(Error::SymbolMissing {
                    symbol: name,
                    msg: "can't resolve internal func",
                }));
            }
        }
        for i in 0..metadata.func_types.len() {
            let a2w_name = format!("wa2xatow{}", i);
            let func_addr = library.get_sym(&a2w_name).ok();
            metadata.trampoline.a2w.push(func_addr);
            let w2a_name = format!("wa2xwtoa{}", i);
            let func_addr = library.get_sym(&w2a_name).ok();
            metadata.trampoline.w2a.push(func_addr);
        }
        metadata.init = library.get_sym(INIT_NAME).ok();
        let dropmaps = metadata.datas.len() + metadata.elems.len();
        metadata.offsets.fill_offset(dropmaps as u32);
        Ok(Module {
            inner: Arc::new(ModuleInner {
                engine: engine.clone(),
                library,
                metadata,
            }),
        })
    }

    // accept wasm only
    #[cfg(feature = "validate")]
    pub fn validate(_engine: &Engine, binary: &[u8]) -> Result<()> {
        wasmparser::validate(binary).context(BinarySnafu)?;
        Ok(())
    }

	#[cfg(all(not(feature = "validate"), feature = "external_aot"))]
	pub fn validate(engine: &Engine, binary: &[u8]) -> Result<()> {
		let tmpdir = tempfile::tempdir_in(&engine.config().cache).context(IOSnafu)?;
        let wasm_path = tmpdir.path().join("module.wasm");
        std::fs::write(&wasm_path, binary).context(IOSnafu)?;
		let config = engine.config();
		let mut cmd = std::process::Command::new(&config.aot_compiler);
		cmd.arg("--validate-only").arg(wasm_path);
		let output = cmd.output().context(IOSnafu)?;
		ensure!(
            output.status.success(),
            AOTSnafu {
                msg: String::from_utf8_lossy(&output.stderr)
            }
        );
		Ok(())
	}

    #[cfg(all(unix, feature = "libloading"))]
    pub(crate) fn load_library(path: impl AsRef<OsStr>) -> Result<AOTLibrary> {
        use libloading::os::unix::{RTLD_LOCAL, RTLD_NOW};
        let lib = unsafe { AOTLibrary::open(Some(path), RTLD_NOW | RTLD_LOCAL) }
            .context(LibloadingSnafu)?;
        Ok(lib)
    }

    #[cfg(all(windows, feature = "libloading"))]
    pub(crate) fn load_library(path: impl AsRef<OsStr>) -> Result<AOTLibrary> {
        let lib = unsafe { AOTLibrary::new(dylib) }.context(LibloadingSnafu)?;
        Ok(lib)
    }

    pub(crate) fn from_wasm_metadata_bytes(
        engine: &Engine,
        bytes: &'static [u8],
    ) -> Result<Metadata> {
        let mut metadata = Metadata::default();
        for payload in Parser::new(0).parse_all(bytes) {
            metadata.parse_section(engine, payload.context(BinarySnafu)?)?;
        }
        Ok(metadata)
    }
}
