use core::mem::MaybeUninit;
use core::ptr::addr_of_mut;
use core::{mem::align_of, ptr::null};

use super::*;

#[repr(C)]
pub struct WasmExecEnv {
    next: *const WasmExecEnv,
    prev: *const WasmExecEnv,
    pub module_inst: *const AOTInstance,
    argv_buf: *const u32,
    native_stack_boundary: *const u8,
    suspend_flags: usize,
    aux_stack_boundary: usize,
    aux_stack_bottom: usize,
    native_symbol: usize,
    attachment: usize,
    user_data: usize,
    cur_frame: usize,
    handle: usize,
    jmpbuf_stack_top: usize,
    wasm_stack_size: u32,
    top_boundary: *const u8,
    top: *const u8, // wasm stack
    pub state: Box<WasiState>,
}

impl WasmExecEnv {
    pub fn new(inst: *const AOTInstance, stack_size: usize) -> Result<*mut Self> {
        let total_size = size_of::<WasmExecEnv>() + stack_size;
        let align = align_of::<WasmExecEnv>();
        let layout = alloc::alloc::Layout::from_size_align(total_size, align).unwrap();
        let ptr = unsafe {
            let ptr = alloc::alloc::alloc(layout);
            ptr.offset(size_of::<WasmExecEnv>() as isize)
                .write_bytes(0, stack_size);
            let env: &mut MaybeUninit<WasmExecEnv> = &mut *(ptr as *mut _);
            let ptr = env.as_mut_ptr();
            addr_of_mut!((*ptr).next).write(null());
            addr_of_mut!((*ptr).prev).write(null());
            addr_of_mut!((*ptr).module_inst).write(inst);
            let argv_buf = Box::leak(Box::new([0; size_of::<u32>() * 64]));
            addr_of_mut!((*ptr).argv_buf).write(argv_buf.as_ptr());
            addr_of_mut!((*ptr).native_stack_boundary).write(null());
            addr_of_mut!((*ptr).suspend_flags).write(0);
            addr_of_mut!((*ptr).aux_stack_boundary).write(0);
            addr_of_mut!((*ptr).state).write(Box::new(WasiState::new()));
            ptr
        };
        Ok(ptr as *mut Self)
    }

    pub fn get_memory(&mut self) -> &mut [u8] {
        use std::ops::DerefMut;
        let instance = unsafe { &*self.module_inst };
        let mems_ptr = instance.memories;
        let mems = unsafe { core::slice::from_raw_parts(*mems_ptr, instance.module.memory.len()) };
        let mem = *mems[0] as *mut AOTMemoryInstance;
        let mem = unsafe { &mut *mem };
        mem.map.deref_mut()
    }
}

#[test]
fn test_offset() {
    use core::mem::size_of;
    use memoffset::offset_of;
    assert_eq!(offset_of!(WasmExecEnv, module_inst), 2 * size_of::<usize>());
    assert_eq!(offset_of!(WasmExecEnv, argv_buf), 3 * size_of::<usize>());
    assert_eq!(
        offset_of!(WasmExecEnv, native_stack_boundary),
        4 * size_of::<usize>()
    );
    assert_eq!(
        offset_of!(WasmExecEnv, suspend_flags),
        5 * size_of::<usize>()
    );
    assert_eq!(
        offset_of!(WasmExecEnv, aux_stack_boundary),
        6 * size_of::<usize>()
    );
    assert_eq!(
        offset_of!(WasmExecEnv, aux_stack_bottom),
        7 * size_of::<usize>()
    );
    assert_eq!(
        offset_of!(WasmExecEnv, native_symbol),
        8 * size_of::<usize>()
    );
    assert_eq!(size_of::<WasmExecEnv>(), 144);
}
