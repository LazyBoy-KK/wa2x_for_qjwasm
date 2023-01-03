use super::*;


#[repr(C)]
struct WasmExecEnv {
    next: *const WasmExecEnv,
    prev: *const WasmExecEnv,
    module_inst: *const (),
    argv_buf: *const u32,
    native_stack_boundary: *const u8,
    suspend_flags: usize,
    aux_stack_boundary: usize,
    aux_stack_bottom: usize,
    native_symbol: *const (),
}

#[test]
fn test_offset() {
    use memoffset::offset_of;
    use core::mem::size_of;
    assert_eq!(offset_of!(WasmExecEnv, module_inst), 2 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, argv_buf), 3 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, native_stack_boundary), 4 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, suspend_flags), 5 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, aux_stack_boundary), 6 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, aux_stack_bottom), 7 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, native_symbol), 8 * size_of::<usize>());
}
