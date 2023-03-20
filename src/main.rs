use runtime::*;

fn main() {
    const HELLO: &'static str = "./tests/hello.c.aot";
    let file = std::fs::File::open(HELLO).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();
    let module = alloc::sync::Arc::new(module);
    let inst = AOTInstance::new(module.clone()).unwrap();
    let env = WasmExecEnv::new(inst, 16384).unwrap();
    let func0 = module.funcs.offset[0];
    let start: extern "C" fn(*mut WasmExecEnv) =
        unsafe { core::mem::transmute(module.text.code.addr.offset(func0 as isize)) };
    start(env);
}
