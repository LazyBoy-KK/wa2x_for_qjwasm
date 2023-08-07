use std::{path::{Path, PathBuf}, sync::Arc};

use wamr_runtime::*;

fn load(file: &Path) -> (Arc<AOTModule>, *mut AOTInstance) {
    let file = std::fs::File::open(file).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();
    let module = Arc::new(module);
    let inst = AOTInstance::new(module.clone()).unwrap();
    (module, inst)
}

fn path_by_arch(prog: &str) -> PathBuf {
    if cfg!(target_arch = "riscv64") {
        PathBuf::from(format!("./tests/{prog}/{prog}.riscv64.aot"))
    } else if cfg!(target_arch = "x86_64") {
        PathBuf::from(format!("./tests/{prog}/{prog}.x86_64.aot"))
    } else {
        todo!()
    }
}

fn add() {
    let file = path_by_arch("add");
    let (module, inst) = load(&file);
    let env = WasmExecEnv::new(inst, 16384).unwrap();
    let func0 = module.funcs.offset[0];
    let add: extern "C" fn(*mut WasmExecEnv, i32, i32) -> i32 =
        unsafe { core::mem::transmute(module.text.code.addr.offset(func0 as isize)) };
    println!("3 + 42 = {}", add(env, 3, 42));
}

fn run(file: &Path) {
    let (module, inst) = load(file);
    let env = WasmExecEnv::new(inst, 16384).unwrap();
    let func0 = module.funcs.offset[0];
    let start: extern "C" fn(*mut WasmExecEnv) =
        unsafe { core::mem::transmute(module.text.code.addr.offset(func0 as isize)) };
    start(env)
}

fn hello() {
    run(&path_by_arch("hello"))
}

fn printf() {
    run(&path_by_arch("printf"))
}

fn coremark() {
    run(&path_by_arch("coremark"))
}

fn main() {
    add();
    hello();
    printf();
    coremark();
}

#[test]
fn test() {
    let file = "./tests/coremark/coremark.x86_64.aot";
    let file = std::fs::File::open(file).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();
}