use core::ffi::{c_int, c_void};

pub extern "C" fn aot_set_exception_with_id() {}
pub extern "C" fn aot_enlarge_memory() {}
pub extern "C" fn aot_check_app_addr_and_convert() {}
pub extern "C" fn aot_call_indirect() {}
extern "C" {
    pub fn memset(addr: *mut c_void, c: c_int, n: usize);
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize);
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize);
}
