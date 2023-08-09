use crate::instance::{InstanceInner, VMContext};

#[no_mangle]
unsafe extern "C" fn wasm_memory_grow(vmctx: *mut VMContext, size: u32) -> u32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let engine = inst.engine();
        let memory = inst.get_memory().unwrap();
        match engine.grow(&memory, size) {
            Ok(old) => old,
            Err(_) => u32::MAX,
        }
    })
}

#[no_mangle]
unsafe extern "C-unwind" fn wasm_trap(_vmctx: *mut VMContext, reason: u32) -> ! {
    panic!("trap with code {}", reason);
}
