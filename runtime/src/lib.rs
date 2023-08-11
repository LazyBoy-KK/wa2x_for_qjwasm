#![feature(lazy_cell)]
#![feature(iterator_try_collect)]
#![feature(const_option)]
#![feature(ascii_char)]
#![feature(offset_of)]
#![feature(vec_into_raw_parts)]

mod builtin;
mod engine;
mod instance;
mod module;
mod wasi;

pub use engine::{Config, Engine};
pub use instance::InstanceInner;
pub use module::{ExportType, ExternType, ImportType, Module, Val};
pub(crate) use wasmparser::ExternalKind;
pub use wasmparser::{FuncType, GlobalType, HeapType, MemoryType, RefType, TableType, ValType};
// Instance, Linker, Store, Global, ExternRef
