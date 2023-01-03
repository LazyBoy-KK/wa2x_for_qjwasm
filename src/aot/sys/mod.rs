use core::ops::{Deref, DerefMut, Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
enum MemState {
    No,
    Ro,
    Rw,
    Rx,
    #[default]
    Uninit,
}

cfg_if::cfg_if! {
    if #[cfg(not(feature = "std"))] {
        mod no_std_impl;
    } else {
        mod std_impl;
        pub use std_impl::StdReader;
    }
}

#[cfg(feature = "std")]
cfg_if::cfg_if! {
    if #[cfg(unix)] {
        // cfg(unix) expand to haiku, freebsd, solaris, linux, netbsd,
        // dragonfly, espidf, apple, aix, illumos, redox, qnx, openbsd, fuchsia,
        // 3ds, l4re, vxworks
        // But we only support linux and apple.
        mod mmap;
    } else if #[cfg(windows)] {
        mod windows;
    } else {
        compile_error!("unsupported")
    }
}

#[derive(Debug)]
pub struct MemMap {
    addr: *const u8,
    size: usize,
    state: MemState,
    range: Range<usize>,
    code: bool,
}

impl Default for MemMap {
    fn default() -> Self {
        MemMap {
            addr: core::ptr::null(),
            size: 0,
            state: MemState::Uninit,
            range: 0..0,
            code: false,
        }
    }
}

impl Deref for MemMap {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        if let MemState::Ro | MemState::Rw | MemState::Rx = self.state {
            unsafe { core::slice::from_raw_parts(self.addr, self.size) }
        } else {
            panic!("Try to read guard page")
        }
    }
}

impl DerefMut for MemMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        if self.state == MemState::Rw {
            unsafe { core::slice::from_raw_parts_mut(self.addr as _, self.size) }
        } else {
            panic!("Try to write read only page")
        }
    }
}
