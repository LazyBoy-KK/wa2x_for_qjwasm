// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(iterator_try_collect)]
#![feature(const_option)]
#![feature(ascii_char)]
#![feature(vec_into_raw_parts)]
#![feature(get_many_mut)]
#![no_std]
#![allow(unused_variables)]
#![allow(unused_imports)]
extern crate alloc;
#[cfg(feature = "std")]
#[macro_use]
extern crate std;

mod builtin;
mod engine;
mod instance;
mod module;
mod unwind;
#[cfg(feature = "wasi")]
pub mod wasi;

use alloc::{boxed::Box, string::String};

use builtin::TrapEnum;
pub use engine::{Config, Engine};
pub use instance::*;
pub use module::{
    ExportType, ExternType, GlobalType, ImportFuncLinkage, ImportType, MemoryType, Module,
    Mutability, TableType, VMGlobal, Val, ValRaw, V128, Metadata, CustomSection, InternalFunc,
	DataItem, ExportItem, ImportItem, ElementItem, ImportFunc,
};
use snafu::prelude::*;
pub use unwind::{catch_unwind, panic_any};
use wasmparser::BinaryReaderError;
pub(crate) use wasmparser::ExternalKind;
pub use wasmparser::{FuncType, HeapType, RefType, ValType};

#[derive(Debug, Snafu)]
#[non_exhaustive]
pub enum Error {
    #[snafu(display("Can't parse file, {source}"))]
    BinaryError {
        source: BinaryReaderError,
    },
    #[cfg(feature = "wat")]
    #[snafu(display("Can't parse file, {source}"))]
    WatError {
        source: wat::Error,
    },
    #[cfg(feature = "std")]
    IOError {
        source: std::io::Error,
    },
    #[snafu(display("Can't parse file, {proposal} is unimplemented"))]
    WIP {
        proposal: &'static str,
    },
    #[snafu(display("Can't parse file, const expression is invalid"))]
    InvalidConstExpr,
    #[snafu(display("Can't parse file, unknown file format"))]
    UnknownFormat,
    #[cfg(feature = "external_aot")]
    #[snafu(display("Compile using external aot compiler failed: {msg}"))]
    AOTError {
        msg: String,
    },
    #[cfg(feature = "libloading")]
    LibloadingError {
        source: libloading::Error,
    },
    #[cfg(feature = "elf_loader")]
    #[snafu(display("ELF loader error: {msg}"))]
    ELFLoaderError {
        msg: String,
    },
    #[snafu(display("Resolve symbol {symbol} failed, {msg}"))]
    SymbolMissing {
        symbol: String,
        msg: &'static str,
    },
    MemoryOverflow,
    TableOverflow,
    TypeMismatch,
    #[snafu(display("incompatible import type"))]
    IncompatibleImport,
    InvalidValue,
    #[snafu(display("unknown import"))]
    UnResolvedImport,
    LinkerError,
    #[snafu(display("trap with reason: {reason}"))]
    Trap {
        reason: TrapEnum,
    },
    #[cfg(feature = "jit")]
    #[snafu(display("JITError: {msg}"))]
    JITError {
        msg: String,
    },
    #[snafu(display("Unknown Error"))]
    Unknown,
    #[cfg(all(feature = "mmap", unix))]
    Errno {
        source: nix::Error,
    },
    #[cfg(all(feature = "mmap", windows))]
    #[snafu(display("WIN32 Error {code:x?}"))]
    Win32Error {
        code: u32,
    },
    Custom {
        error: Box<dyn std::error::Error + Send + Sync>,
    },
}

impl Error {
    pub fn memory_overflow<T>() -> Result<T> {
        Err(Box::new(Error::MemoryOverflow))
    }

    pub fn table_overflow<T>() -> Result<T> {
        Err(Box::new(Error::TableOverflow))
    }

    pub fn invalid_const_expr<T>() -> Result<T> {
        Err(Box::new(Error::InvalidConstExpr))
    }

    pub fn unknown_format<T>() -> Result<T> {
        Err(Box::new(Error::UnknownFormat))
    }

    pub fn type_mismatch<T>() -> Result<T> {
        Err(Box::new(Error::TypeMismatch))
    }

    pub fn unresolved_import<T>() -> Result<T> {
        Err(Box::new(Error::UnResolvedImport))
    }

    pub fn linker_error<T>() -> Result<T> {
        Err(Box::new(Error::LinkerError))
    }
}

pub type Result<T> = core::result::Result<T, Box<Error>>;

pub struct ProcExitCode(pub i32);
