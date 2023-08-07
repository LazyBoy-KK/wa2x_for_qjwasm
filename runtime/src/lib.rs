#![feature(lazy_cell)]
#![feature(iterator_try_collect)]
#![feature(const_option)]
#![feature(ascii_char)]
#![feature(offset_of)]
#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(dead_code)]

mod builtin;
mod engine;
mod instance;
mod module;
mod wasi;

pub use engine::{Config, Engine};
pub use module::Module;
pub use instance::InstanceInner;