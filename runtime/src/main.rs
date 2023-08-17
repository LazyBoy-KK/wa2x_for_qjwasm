use std::path::PathBuf;

use runtime::{Config, Engine, InstanceInner, Module};

fn main() {
    color_eyre::install().unwrap();
    let dylib = std::env::args()
        .nth(1)
        .expect("first arg: path to so/dylib/dll");
    let mut config = Config::default();
    // config.aot_compiler = PathBuf::from("/var/tmp/rust/debug/wasm-llvm");
    let engine = Engine::new(config).unwrap();
    let module = unsafe { Module::from_trusted_file(&engine, &dylib).unwrap() };
    let mut instance = InstanceInner::new(module).unwrap();
    unsafe { instance.as_mut().start().unwrap() }
}
