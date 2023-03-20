use super::*;

macros::register_function! {
    WASI_SYMBOL_MAP = [
        fd_write
    ]
}

pub(crate) fn lookup_builtin_function(
    module: &str,
    name: &str,
    _ty: &AOTFuncType,
) -> Option<*const u8> {
    if module != "wasi_snapshot_preview1" {
        return None;
    }
    WASI_SYMBOL_MAP.get(name).map(|p| *p as *const u8)
}

extern "C" fn random_get(env: *mut WasmExecEnv, ptr: i32, size: i32) -> i32 {
    0i32
}

extern "C" fn fd_write(
    env: *mut WasmExecEnv,
    fd: i32,
    iovs_ptr: *mut u32,
    iovs_len: i32,
    rp:  *mut u32,
) -> i32 {
    if fd != 1 && fd != 2 {
        todo!("Unsupported fd: {}", fd);
    }
    let mut size = 0u32;
    let mem = get_memory(unsafe { &mut *env });
    unsafe {
        let iov = iovs_ptr as *mut [u32; 2];
        let iov = std::slice::from_raw_parts(iov, iovs_len as usize);
        for [ptr, len] in iov {
            let bytes = mem
                .get_mut(*ptr as usize..)
                .and_then(|arr| arr.get_mut(..*len as usize))
                .expect("pointer/length out of bounds");
            size += *len;
            print!("{}", String::from_utf8_lossy(bytes))
        }
        rp.write_unaligned(size);
    }
    0i32
}

fn get_memory<'w>(env: &'w mut WasmExecEnv) -> &'w mut [u8] {
    use std::ops::DerefMut;
    let instance = unsafe { &*env.module_inst };
    let mems_ptr = instance.memories;
    let mems = unsafe { core::slice::from_raw_parts(*mems_ptr, instance.module.memory.len()) };
    let mem = *mems[0] as *mut AOTMemoryInstance;
    let mem = unsafe { &mut *mem };
    mem.map.deref_mut()
}
