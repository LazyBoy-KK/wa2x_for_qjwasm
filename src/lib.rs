#![cfg_attr(not(feature = "std"), no_std)]
#![feature(const_option)]

extern crate alloc;

macro_rules! check {
    ($($code: tt)*) => {
        if cfg!(not(features = "no-check")) {
            snafu::ensure!($($code)*);
        }
    };
}

mod aot;

pub use aot::*;

#[test]
fn test2() {
    const HELLO: &'static str = "/home/han/Project/runtime/hello.amd64.aot";
    const ADD: &'static str = "/home/han/Project/runtime/add.amd64.aot";
    const CORE: &'static str = "/home/han/Project/runtime/coremark.aot";
    const CORE_NOPIC: &'static str = "/home/han/Project/runtime/coremark.nopic.aot";

    let file = std::fs::File::open(CORE).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();

    aot::AOTInstance::new(alloc::sync::Arc::new(module)).unwrap();
}
