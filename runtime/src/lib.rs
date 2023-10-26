// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(lazy_cell)]
#![feature(iterator_try_collect)]
#![feature(const_option)]
#![feature(ascii_char)]
#![feature(offset_of)]
#![cfg_attr(not(feature = "std"), no_std)]
#![allow(unused_variables)]
#![allow(unused_imports)]
extern crate alloc;

mod builtin;
mod engine;
mod instance;
mod module;
mod unwind;
#[cfg(feature = "wasi")]
pub mod wasi;

use alloc::string::String;

pub use engine::{Config, Engine};
pub use instance::*;
pub use module::{
    ExportType, ExternType, GlobalType, ImportType, MemoryType, Module, Mutability, TableType, Val,
};
use snafu::prelude::*;
pub(crate) use unwind::catch_unwind;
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
    #[snafu(display("Resolve symbol {symbol} failed, {msg}"))]
    SymbolMissing {
        symbol: String,
        msg: &'static str,
    },
    MemoryOverflow,
    MemoryOutofBound,
    TableOverflow,
    TypeMismatch,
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
}

pub type Result<T> = core::result::Result<T, Box<Error>>;
