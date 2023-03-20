//! Clear instruction cache
//!
//! Reference:
//! - llvm-project/compiler-rt/lib/builtins/clear_cache.c
//! - v8/src/codegen: CpuFeatures::FlushICache
#![cfg_attr(not(feature = "c"), no_std)]

#[cfg(windows)]
mod windows {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-flushinstructioncache
    //
    // available at least since xp/2003.
    #[inline]
    pub unsafe fn clear_icache(start: *const u8, len: usize) -> Result<(), ()> {
        let ret = FlushInstructionCache(GetCurrentProcess(), self.addr as _, self.size);
        if ret == 0 {
            Err(())
        } else {
            Ok(())
        }
    }
}

#[cfg(target_vendor = "apple")]
mod apple {
    use core::ffi::c_void;
    // available since macOS 10.5, iOS 2.0 and all watchOS, tcOS, ipadOS
    // libkern/OSCacheControl.h
    extern "C" {
        fn sys_icache_invalidate(start: *const c_void, len: usize);
    }
    #[inline]
    pub unsafe fn clear_icache(start: *const u8, len: usize) -> Result<(), ()> {
        sys_icache_invalidate(start as _, len);
        Ok(())
    }
}

mod arm {}

mod aarch64 {}

mod riscv {}

mod noop {
    #[inline]
    pub unsafe fn clear_icache(_start: *const u8, _len: usize) -> Result<(), ()> {
        Ok(())
    }
}

#[cfg(feature = "c")]
mod c {
    use core::ffi::c_void;
    extern "C" {
        fn __clear_cache(start: *const c_void, end: *const c_void);
    }
    #[inline]
    pub unsafe fn clear_icache(start: *const u8, len: usize) -> Result<(), ()> {
        __clear_cache(start as _, start.offset(len as isize) as _);
        Ok(())
    }
}

cfg_if::cfg_if! {
    if #[cfg(any(target_arch = "x86", target_arch = "x86_64"))] {
        pub use noop::clear_icache;
    } else if #[cfg(windows)] {
        pub use windows::clear_icache;
    } else if #[cfg(target_vendor = "apple")] {
        pub use apple::clear_icache;
    } else if #[cfg(feature = "c")] {
        pub use c::clear_icache;
    } else if #[cfg(target_arch = "arm")] {
        pub use arm::clear_icache;
    } else if #[cfg(target_arch = "aarch64")] {
        pub use aarch64::clear_icache;
    } else {
        pub use noop::clear_icache;
    }
}
