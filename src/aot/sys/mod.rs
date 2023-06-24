use core::{
    num::NonZeroUsize,
    ops::{Deref, DerefMut},
};
use super::*;

const WASM_MEM_GUARD_SIZE: NonZeroUsize = NonZeroUsize::new(2 * 2usize.pow(32)).unwrap();

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
#[repr(C)]
pub enum MmapState {
    Ro,
    Rw,
    RwNx,
    Rx,
    Mem,
    #[default]
    Uninit,
}

impl MmapState {
    fn can_read(&self) -> bool {
        *self != MmapState::Uninit
    }

    fn can_write(&self) -> bool {
        matches!(self, MmapState::Mem | MmapState::Rw | MmapState::RwNx)
    }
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
        // But we only support linux and apple currently.
        // Maybe works on haiku, freebsd, solaris, netbsd, dragonfly, openbsd.
        mod mmap;
    } else if #[cfg(windows)] {
        mod windows;
    } else {
        compile_error!("unsupported");
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct MemMap {
    pub addr: *const u8,
    pub size: usize,
    pub valid_size: usize,
    pub state: MmapState,
}

impl Default for MemMap {
    fn default() -> Self {
        MemMap {
            addr: core::ptr::null(),
            valid_size: 0,
            size: 0,
            state: MmapState::Uninit,
        }
    }
}

impl Deref for MemMap {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        if self.state.can_read() {
            unsafe { core::slice::from_raw_parts(self.addr, self.valid_size) }
        } else {
            panic!("Try to read guard page")
        }
    }
}

impl DerefMut for MemMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        if self.state.can_write() {
            unsafe { core::slice::from_raw_parts_mut(self.addr as _, self.valid_size) }
        } else {
            panic!("Try to write read only page")
        }
    }
}

pub trait PageAllocator {
    /// Allocate pages for AOT data or code
    fn new(&mut self, size: NonZeroUsize, code: bool) -> Result<MemMap>;
    /// Allocate pages for WebAssembly Memory
    fn new_mem(&mut self, size: NonZeroUsize) -> Result<MemMap>;
    /// Grow WebAssembly Memory
    fn grow(&mut self, map: &mut MemMap, size: NonZeroUsize) -> Result<()>;
    /// Map memory to read only
    fn map_ro(&mut self, map: &mut MemMap) -> Result<()>;
    /// Map memory to read & write
    fn map_rw(&mut self, map: &mut MemMap) -> Result<()>;
    /// Map memory to read & executable
    fn map_rx(&mut self, map: &mut MemMap) -> Result<()>;
    /// Free pages
    fn free(&mut self, map: MemMap);
}