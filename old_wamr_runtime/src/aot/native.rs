use core::{
    ffi::{c_int, c_void},
    ops::Deref,
};

use crate::AOTInstance;

use super::exec::WasmExecEnv;

pub extern "C" fn aot_set_exception_with_id(inst: *mut AOTInstance, id: u32) {
    unsafe { core::intrinsics::breakpoint() };
    panic!("exception: {}", id)
}

pub extern "C" fn aot_invoke_native(
    exec_env: *mut WasmExecEnv,
    func_idx: u32,
    argc: u32,
    argv: *const u32,
) {
    todo!()
}
pub extern "C" fn aot_call_indirect(
    exec_env: *mut WasmExecEnv,
    table_idx: u32,
    table_elem_idx: u32,
    argc: u32,
    argv: *const u32,
) {
    todo!()
}
pub extern "C" fn aot_enlarge_memory(inst: *mut AOTInstance, page_count: u32) {
    todo!()
}
pub extern "C" fn aot_set_exception(inst: *mut AOTInstance, exception: *const u8) {
    todo!()
}
pub extern "C" fn aot_check_app_addr_and_convert(
    inst: *mut AOTInstance,
    is_str: bool,
    app_buf_addr: u32,
    app_buf_size: u32,
    native_addr: *mut *const u8,
) -> bool {
    let instance = unsafe { &mut *inst };
    let mems_ptr = instance.memories;
    let mems = unsafe { core::slice::from_raw_parts(*mems_ptr, instance.module.memory.len()) };
    let mem = *mems[0] as *mut crate::AOTMemoryInstance;
    let mem = unsafe { &mut *mem };
    let mem = mem.map.deref();
    let addr = &mem[app_buf_addr as usize];
    unsafe { native_addr.write(addr as *const u8) };
    true
}

extern "C" {
    pub fn memset(addr: *mut c_void, c: c_int, n: usize);
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize);
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize);
}
