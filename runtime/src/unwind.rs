// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::boxed::Box;
use core::{any::Any, cell::Cell, panic::UnwindSafe, ptr::null_mut, sync::atomic::AtomicBool};

use crate::{builtin::TrapEnum, Error, Result, VMContext};

#[cfg(all(feature = "std", any(target_pointer_width = "64", feature = "softmmu")))]
thread_local! {
    static CUR_INST: Cell<Option<*mut VMContext>> = Cell::new(None);
}

fn map_err(e: Box<dyn Any + Send>) -> Box<Error> {
    match e.downcast::<Box<Error>>() {
        Ok(e) => *e,
        Err(e) => {
            if let Some(code) = e.downcast_ref::<crate::builtin::TrapCode>() {
                let reason = TrapEnum::from(*code);
                #[cfg(all(
                    unix,
                    feature = "std",
                    any(target_pointer_width = "64", feature = "softmmu")
                ))]
                {
                    use nix::sys::signal;
                    match reason {
                        TrapEnum::MemoryOutOfBounds => {
                            let mut sigset = signal::SigSet::empty();
                            sigset.add(signal::SIGSEGV);
                            sigset.add(signal::SIGBUS);
                            signal::pthread_sigmask(
                                signal::SigmaskHow::SIG_UNBLOCK,
                                Some(&sigset),
                                None,
                            )
                            .unwrap();
                        }
                        #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
                        TrapEnum::IntegerDivisionByZero | TrapEnum::IntegerOverflow => {
                            let mut sigset = signal::SigSet::empty();
                            sigset.add(signal::SIGFPE);
                            signal::pthread_sigmask(
                                signal::SigmaskHow::SIG_UNBLOCK,
                                Some(&sigset),
                                None,
                            )
                            .unwrap();
                        }
                        _ => {}
                    }
                }
                return Box::new(Error::Trap { reason });
            }
            #[cfg(all(feature = "wasi", feature = "std"))]
            if let Some(code) = e.downcast_ref::<crate::wasi::ProcExitCode>() {
                std::process::exit(code.0)
            }
            Box::new(Error::Unknown)
        }
    }
}

#[cfg(all(
    feature = "std",
    not(feature = "unwinding"),
    not(feature = "disable_unwind")
))]
#[inline]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    // std::panic::panic_any will trigger default panic hook
    // which print a message to stderr, but this function do not.
    std::panic::resume_unwind(Box::new(msg))
}

#[cfg(all(
    feature = "std",
    not(feature = "unwinding"),
    not(feature = "disable_unwind")
))]
#[inline]
pub fn catch_unwind<F: Fn() + UnwindSafe>(ctx: *mut VMContext, f: F) -> Result<()> {
    #[cfg(all(feature = "std", any(target_pointer_width = "64", feature = "softmmu")))]
    CUR_INST.set(Some(ctx));
    match std::panic::catch_unwind(f) {
        Ok(_) => Ok(()),
        Err(e) => match e.downcast::<Box<Error>>() {
            Ok(e) => Err(*e),
            Err(e) => Err(map_err(e)),
        },
    }
}

#[cfg(all(feature = "unwinding", not(feature = "disable_unwind")))]
#[inline]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    unwinding::panic::begin_panic(Box::new(msg));
    core::intrinsics::abort();
}

#[cfg(all(feature = "unwinding", not(feature = "disable_unwind")))]
#[inline]
pub fn catch_unwind<F: Fn() + UnwindSafe>(ctx: *mut VMContext, f: F) -> Result<()> {
    #[cfg(all(feature = "std", any(target_pointer_width = "64", feature = "softmmu")))]
    CUR_INST.set(Some(ctx));
    match unwinding::panic::catch_unwind(f) {
        Ok(_) => Ok(()),
        Err(e) => match e.downcast::<Box<Error>>() {
            Ok(e) => Err(*e),
            Err(e) => Err(map_err(e)),
        },
    }
}

#[cfg(any(
    feature = "disable_unwind",
    all(not(feature = "unwinding"), not(feature = "std")),
    feature = "unwind_is_broken_in_signal_handler"
))]
thread_local! {
    static JMPBUF_PTR: Cell<*mut usize> = Cell::new(null_mut());
    static ERROR: Cell<Option<Box<dyn Any + Send>>> = Cell::new(None);
}

#[cfg(any(
    feature = "disable_unwind",
    all(not(feature = "unwinding"), not(feature = "std"))
))]
#[inline]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    extern "C" {
        fn wa2x_longjmp(buf: *mut usize);
    }
    ERROR.set(Some(Box::new(msg)));
    let ptr = JMPBUF_PTR.get();
    unsafe { wa2x_longjmp(ptr) };
    core::intrinsics::abort();
}

#[cfg(any(
    feature = "disable_unwind",
    all(not(feature = "unwinding"), not(feature = "std"))
))]
#[inline]
pub fn catch_unwind<F: Fn() + UnwindSafe>(ctx: *mut VMContext, mut f: F) -> Result<()> {
    extern "C" {
        fn wa2x_setjmp(buf: *mut usize, callback: extern "C" fn(*mut u8), payload: *mut u8) -> i32;
    }
    let mut jmpbuf = [0usize; 5];
    JMPBUF_PTR.set(jmpbuf.as_mut_ptr());
    #[cfg(all(feature = "std", any(target_pointer_width = "64", feature = "softmmu")))]
    CUR_INST.set(Some(ctx));
    let res = unsafe {
        wa2x_setjmp(
            jmpbuf.as_mut_ptr(),
            callback::<F>,
            &mut f as *mut F as *mut u8,
        )
    };

    extern "C" fn callback<F: Fn()>(payload: *mut u8) {
        unsafe { (*(payload as *mut F))() }
    }

    if res != 0 {
        let err = ERROR.take();
        let err = map_err(err.unwrap_or_else(|| Box::new(Error::Unknown)));
        Err(err)
    } else {
        Ok(())
    }
}

pub fn init() {
    #[cfg(all(
        unix,
        feature = "std",
        any(target_pointer_width = "64", feature = "softmmu")
    ))]
    {
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| init_signal_handler())
    }
    #[cfg(all(feature = "unwinding", feature = "elf_loader"))]
    {
        static FINDED_INIT: AtomicBool = AtomicBool::new(false);
        if !FINDED_INIT.fetch_or(true, core::sync::atomic::Ordering::SeqCst) {
            use crate::module::loader::eh_finder::EH_FINDER;
            use unwinding::custom_eh_frame_finder::set_custom_eh_frame_finder;
            set_custom_eh_frame_finder(unsafe { &EH_FINDER }).unwrap();
        }
    }
}

// ## signal.h:
// https://man.freebsd.org/cgi/man.cgi?query=siginfo&apropos=0&sektion=3&manpath=FreeBSD+14.0-RELEASE&arch=default&format=html
// https://man7.org/linux/man-pages/man2/sigaction.2.html
// signal handler and unwind:
// https://maskray.me/blog/2022-04-10-unwinding-through-signal-handler
// ## unwind in signal handler works on:
// * x86_64 linux glibc (gcc libgcc_s) (llvm libunwind)
// * x86_64 linux musl (gcc libgcc_s) (llvm libunwind)
// note that upstream musl don't support this, you need apply a patch and rebuild musl
// https://github.com/12101111/overlay/tree/master/sys-libs/musl/files/add_eh_frame_to_restore_rt.patch
// note that this patch use code from bionic libc (AOSP)
// * x86_64 macOS (test using rosetta2)
// * aarch64 linux glibc (gcc libgcc_s) (llvm libunwind)
// * aarch64 linux musl  (gcc libgcc_s) (llvm libunwind)
// * aarch64 linux android (ndk/llvm libunwind)
// * riscv64 linux glibc (gcc libgcc_s) (llvm libunwind)
// * riscv64 linux musl (gcc libgcc_s) (llvm libunwind) note that qemu-user is broken for libunwind
// https://github.com/llvm/llvm-project/commit/f56ea14c299490671c1c157a6fb08ce3e452be2d
// ## don't work
// * aarch64 macOS (broken by ARM PAC?)
// To make aarch64 macOS work, see https://github.com/bytecodealliance/wasmtime/pull/2723
// ## not tested
// * x86_64 linux android (maybe works, musl patch use same assembly code)
// * riscv64 linux android (unstable target)
#[cfg(all(
    unix,
    feature = "std",
    any(target_pointer_width = "64", feature = "softmmu")
))]
fn init_signal_handler() {
    use crate::{builtin::TrapCode, InstanceInner};
    use core::{
        ffi::c_void,
        mem::{zeroed, MaybeUninit},
        ptr::null_mut,
    };
    use nix::libc::{
        raise, sigaction, sigemptyset, siginfo_t, signal, sigset_t, SA_SIGINFO, SIGBUS, SIGFPE,
        SIGSEGV, SIG_DFL,
    };

    static mut OLD_SIGSEGV_HANDLER: Option<sigaction> = None;
    static mut OLD_SIGBUS_HANDLER: Option<sigaction> = None;
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    static mut OLD_SIGFPE_HANDLER: Option<sigaction> = None;

    unsafe extern "C-unwind" fn memory_outofbound_handler(
        sig: i32,
        siginfo: *mut siginfo_t,
        ucontext: *mut c_void,
    ) {
        let siginfo = unsafe { siginfo.as_ref().unwrap() };
        let fault_address = unsafe { siginfo.si_addr() as usize };

        if let Some(inst) = CUR_INST.get() {
            let mem = InstanceInner::from_vmctx(inst, |inst| {
                let mem = inst.get_memory()?;
                Some((mem.data_ptr() as usize, mem.size()))
            });
            if let Some((base, size)) = mem {
                #[cfg(not(feature = "softmmu"))]
                if (base..base + crate::engine::MAX_MEM.get()).contains(&fault_address) {
                    panic_any(TrapCode(TrapEnum::MemoryOutOfBounds as i32));
                }
                #[cfg(feature = "softmmu")]
                {
                    if (0..0x10000).contains(&fault_address) {
                        panic_any(TrapCode(TrapEnum::MemoryOutOfBounds as i32));
                    }
                }
            }
        }
        if sig == SIGSEGV {
            sigaction(sig, OLD_SIGSEGV_HANDLER.as_mut().unwrap(), null_mut());
        } else if sig == SIGBUS {
            sigaction(sig, OLD_SIGBUS_HANDLER.as_mut().unwrap(), null_mut());
        } else {
            std::process::abort()
        }
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    unsafe extern "C-unwind" fn sigfpe_handler(
        sig: i32,
        siginfo: *mut siginfo_t,
        ucontext: *mut c_void,
    ) {
        // TODO: lookup the fault instruction address and type
        if let Some(inst) = CUR_INST.get() {
            panic_any(TrapCode(TrapEnum::IntegerDivisionByZero as i32));
        }

        sigaction(sig, OLD_SIGFPE_HANDLER.as_mut().unwrap(), null_mut());
    }

    let mut action: sigaction = unsafe { zeroed() };
    action.sa_sigaction = memory_outofbound_handler as _;
    action.sa_flags = SA_SIGINFO;

    unsafe {
        OLD_SIGSEGV_HANDLER = Some(zeroed());
        OLD_SIGBUS_HANDLER = Some(zeroed());
        sigaction(SIGSEGV, &action, OLD_SIGSEGV_HANDLER.as_mut().unwrap());
        sigaction(SIGBUS, &action, OLD_SIGBUS_HANDLER.as_mut().unwrap());
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    unsafe {
        action.sa_sigaction = sigfpe_handler as _;
        OLD_SIGFPE_HANDLER = Some(zeroed());
        sigaction(SIGFPE, &action, OLD_SIGFPE_HANDLER.as_mut().unwrap());
    }
}
