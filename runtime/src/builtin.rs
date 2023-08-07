use crate::instance::VMContext;

#[no_mangle]
unsafe extern "C" fn wasm_memory_grow(_vmctx: *mut VMContext, size: u32) -> u32 {
    0
}

#[no_mangle]
unsafe extern "C-unwind" fn wasm_trap(_vmctx: *mut VMContext, reason: u32) -> ! {
    panic!("trap with code {}", reason);
}
