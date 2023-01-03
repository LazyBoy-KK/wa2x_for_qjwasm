use core::num::NonZeroUsize;

use super::*;
use crate::aot::*;

use nix::sys::mman;

impl MemMap {
    pub fn new(size: NonZeroUsize, code: bool) -> Result<Self> {
        let prot_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let mut map_flags = mman::MapFlags::MAP_ANON;
        map_flags |= mman::MapFlags::MAP_PRIVATE;
        #[cfg(target_vendor = "apple")]
        if code {
            map_flags |= mman::MapFlags::MAP_JIT;
        }
        let addr =
            unsafe { mman::mmap(None, size, prot_flags, map_flags, -1, 0) }.context(ErrnoSnafu)?;
        #[cfg(target_vendor = "apple")]
        if code {
            unsafe { libc::pthread_jit_write_protect_np(0) };
        }
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            range: 0..size.into(),
            state: MemState::Rw,
            code,
        })
    }

    pub fn map_ro(&mut self) -> Result<()> {
        if self.code {
            panic!("Can't map code page to RO")
        }
        unsafe { mman::mprotect(self.addr as _, self.size, mman::ProtFlags::PROT_READ) }
            .context(ErrnoSnafu)?;
        self.state = MemState::Ro;
        Ok(())
    }

    pub fn map_rw(&mut self) -> Result<()> {
        #[cfg(target_vendor = "apple")]
        if self.code {
            unsafe { libc::pthread_jit_write_protect_np(0) };
            self.state = MemState::Rw;
            return Ok(());
        }
        unsafe {
            mman::mprotect(
                self.addr as _,
                self.size,
                mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE,
            )
        }
        .context(ErrnoSnafu)?;
        self.state = MemState::Rw;
        Ok(())
    }

    pub fn map_rx(&mut self) -> Result<()> {
        if !self.code {
            panic!("Can't map data page to RX")
        }
        #[cfg(target_vendor = "apple")]
        {
            unsafe { libc::pthread_jit_write_protect_np(1) };
        }
        #[cfg(not(target_vendor = "apple"))]
        {
            unsafe {
                mman::mprotect(
                    self.addr as _,
                    self.size,
                    mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_EXEC,
                )
            }
            .context(ErrnoSnafu)?;
        }
        unsafe { clear_icache::clear_icache(self.addr, self.size) }.unwrap();
        self.state = MemState::Rx;
        Ok(())
    }
}

impl Drop for MemMap {
    fn drop(&mut self) {
        unsafe {
            let res = mman::munmap(self.addr as _, self.size);
            // https://stackoverflow.com/questions/43743555/munmap-failure-with-enomem-with-private-anonymous-mapping
            // It won't failed
            drop(res);
        }
    }
}
