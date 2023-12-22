// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::boxed::Box;
use core::{any::Any, panic::UnwindSafe, sync::atomic::AtomicBool};

#[cfg(all(unix, feature = "mmap", target_pointer_width = "64"))]
use std::cell::Cell;

#[cfg(all(unix, feature = "mmap", target_pointer_width = "64"))]
thread_local! {
    static CUR_INST: Cell<Option<*mut VMContext>> = Cell::new(None);
}

use crate::{builtin::TrapEnum, Error, Result, VMContext};

fn map_err(e: Box<dyn Any + Send>) -> Box<Error> {
    match e.downcast::<Box<Error>>() {
        Ok(e) => *e,
        Err(e) => {
            if let Some(code) = e.downcast_ref::<crate::builtin::TrapCode>() {
                return Box::new(Error::Trap {
                    reason: TrapEnum::from(*code),
                });
            }
            #[cfg(all(feature = "wasi", feature = "std"))]
            if let Some(code) = e.downcast_ref::<crate::wasi::ProcExitCode>() {
                std::process::exit(code.0)
            }
            Box::new(Error::Unknown)
        }
    }
}

#[cfg(all(feature = "std", not(feature = "unwinding")))]
#[inline]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    // note that std::panic::panic_any will trigger default panic hook
    // which print a message to stderr
    std::panic::resume_unwind(Box::new(msg))
}

#[cfg(all(feature = "std", not(feature = "unwinding")))]
#[inline(never)]
pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(ctx: *mut VMContext, f: F) -> Result<R> {
    #[cfg(all(unix, feature = "std", target_pointer_width = "64"))]
    CUR_INST.set(Some(ctx));
    match std::panic::catch_unwind(f) {
        Ok(r) => Ok(r),
        Err(e) => match e.downcast::<Box<Error>>() {
            Ok(e) => Err(*e),
            Err(e) => Err(map_err(e)),
        },
    }
}

#[cfg(feature = "unwinding")]
#[inline]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    unwinding::panic::begin_panic(Box::new(msg));
    core::intrinsics::abort();
}

#[cfg(feature = "unwinding")]
#[inline(never)]
pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(ctx: *mut VMContext, f: F) -> Result<R> {
    #[cfg(all(unix, feature = "std", target_pointer_width = "64"))]
    CUR_INST.set(Some(ctx));
    match unwinding::panic::catch_unwind(f) {
        Ok(r) => Ok(r),
        Err(e) => match e.downcast::<Box<Error>>() {
            Ok(e) => Err(*e),
            Err(e) => Err(map_err(e)),
        },
    }
}

#[cfg(not(any(feature = "unwinding", feature = "std")))]
#[inline]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    // TODO: setjmp longjmp
    // https://github.com/rust-lang/rfcs/issues/2625
    // https://docs.rs/setjmp/latest/setjmp/
    core::intrinsics::abort();
}

#[cfg(not(any(feature = "unwinding", feature = "std")))]
#[inline(never)]
pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(_ctx: *mut VMContext, f: F) -> Result<R> {
    Ok(f())
}

pub fn init() {
    #[cfg(all(unix, feature = "mmap", target_pointer_width = "64"))]
    {
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| init_signal_handler())
    }
}

// signal.h:
// https://man.freebsd.org/cgi/man.cgi?query=siginfo&apropos=0&sektion=3&manpath=FreeBSD+14.0-RELEASE&arch=default&format=html
// https://man7.org/linux/man-pages/man2/sigaction.2.html
// signal handler and unwind:
// https://maskray.me/blog/2022-04-10-unwinding-through-signal-handler
// works on
// * x86_64 linux glibc (gcc libgcc_s) (llvm libunwind)
// * x86_64 linux musl (gcc libgcc_s) (llvm libunwind)
// note that musl don't support this, you need apply a patch and rebuild musl
// https://github.com/12101111/overlay/tree/master/sys-libs/musl/files/add_eh_frame_to_restore_rt.patch
// note that this patch use code from bionic libc (AOSP)
// * x86_64 macOS (test using rosetta2)
// * aarch64 linux glibc (gcc libgcc_s) (llvm libunwind)
// * aarch64 linux musl  (gcc libgcc_s) (llvm libunwind)
// * aarch64 linux android (ndk/llvm libunwind)
// * riscv64 linux glibc (gcc libgcc_s) (llvm libunwind)
// * riscv64 linux musl (gcc libgcc_s) (llvm libunwind) note that qemu-user is broken for libunwind
// https://github.com/llvm/llvm-project/commit/f56ea14c299490671c1c157a6fb08ce3e452be2d
// don't work
// * aarch64 macOS (broken by ARM PAC?)
// To make aarch64 macOS work, see https://github.com/bytecodealliance/wasmtime/pull/2723
// not tested
// * x86_64 linux android (useless)
// * riscv64 linux android (unstable target)
#[cfg(all(unix, feature = "mmap", target_pointer_width = "64"))]
fn init_signal_handler() {
    use core::{
        ffi::c_void,
        mem::{zeroed, MaybeUninit},
        ptr::null_mut,
    };
    use nix::libc::{
        raise, sigaction, sigemptyset, siginfo_t, signal, sigset_t, SA_SIGINFO, SIGBUS, SIGSEGV,
        SIG_DFL,
    };

    use crate::{builtin::TrapCode, InstanceInner};

    unsafe extern "C-unwind" fn handler(sig: i32, siginfo: *mut siginfo_t, ucontext: *mut c_void) {
        let siginfo = unsafe { siginfo.as_ref().unwrap() };
        let fault_address = unsafe { siginfo.si_addr() as usize };

        if let Some(inst) = CUR_INST.get() {
            let mem = InstanceInner::from_vmctx(inst, |inst| {
                let mem = inst.get_memory()?;
                Some((mem.data_ptr() as usize, mem.size()))
            });
            if let Some((base, size)) = mem {
                if (base..base + crate::engine::MAX_MEM.get()).contains(&fault_address) {
                    eprintln!("fault address: {fault_address:0x?}, memory base: {base:0x?}, memory size: {size:0x?} pages, memory offset: {:0x?}", fault_address - base);
                    panic_any(TrapCode(TrapEnum::MemoryOutOfBounds as i32));
                }
            }
        }
        let mut action: sigaction = zeroed();
        action.sa_sigaction = SIG_DFL;
        sigaction(sig, &action, null_mut());
    }

    let mut action: sigaction = unsafe { zeroed() };
    action.sa_sigaction = handler as _;
    action.sa_flags = SA_SIGINFO;

    unsafe {
        sigaction(SIGSEGV, &action, null_mut());
        sigaction(SIGBUS, &action, null_mut());
    }
}
