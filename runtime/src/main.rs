use runtime::{Engine, Config, Module, InstanceInner};

fn main() {
    color_eyre::install().unwrap();
    let dylib = std::env::args()
        .nth(1)
        .expect("first arg: path to so/dylib/dll");
    let config = Config::default();
    let engine = Engine::new(config).unwrap();
    let module = unsafe { Module::from_aot_file(&engine, &dylib).unwrap() };
    let mut instance = InstanceInner::new(module).unwrap();
    unsafe { instance.as_mut().start().unwrap() }
}
