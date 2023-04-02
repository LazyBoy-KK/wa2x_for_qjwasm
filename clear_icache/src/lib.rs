//! Clear instruction cache
//!
//! Reference:
//! - llvm-project/compiler-rt/lib/builtins/clear_cache.c
//! - v8/src/codegen: CpuFeatures::FlushICache
#![cfg_attr(not(feature = "c"), no_std)]

cfg_if::cfg_if! {
    if #[cfg(any(target_arch = "x86", target_arch = "x86_64"))] {
        // https://devblogs.microsoft.com/oldnewthing/20190902-00/?p=102828
        #[inline]
        pub unsafe fn clear_icache(_start: *const u8, _len: usize) -> Result<(), ()> {
            Ok(())
        }
    } else if #[cfg(windows)] {
        use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        // https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-flushinstructioncache
        //
        // available at least since xp/2003.
        #[inline]
        pub unsafe fn clear_icache(start: *const u8, len: usize) -> Result<(), ()> {
            let ret = FlushInstructionCache(GetCurrentProcess(), start as _, len);
            if ret == 0 {
                Err(())
            } else {
                Ok(())
            }
        }
    } else if #[cfg(target_vendor = "apple")] {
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
    } else if #[cfg(feature = "c")] {
        use core::ffi::c_void;
        extern "C" {
            fn __clear_cache(start: *const c_void, end: *const c_void);
        }
        #[inline]
        pub unsafe fn clear_icache(start: *const u8, len: usize) -> Result<(), ()> {
            __clear_cache(start as _, start.offset(len as isize) as _);
            Ok(())
        }
    } else if #[cfg(target_arch = "arm")] {
    } else if #[cfg(target_arch = "aarch64")] {
    } else {
    }
}
