use core::num::NonZeroUsize;

use super::*;
use crate::aot::*;

use nix::sys::mman;

const WASM_MEM_GUARD_SIZE: NonZeroUsize = NonZeroUsize::new(2 * 2usize.pow(32)).unwrap();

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
        let state = if code { MmapState::RwNx } else { MmapState::Rw };
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            valid_size: size.into(),
            state,
        })
    }

    pub fn new_mem(size: NonZeroUsize) -> Result<Self> {
        let prot_flags = mman::ProtFlags::PROT_NONE;
        let mut map_flags = mman::MapFlags::MAP_ANON;
        map_flags |= mman::MapFlags::MAP_PRIVATE;
        let addr = unsafe { mman::mmap(None, WASM_MEM_GUARD_SIZE, prot_flags, map_flags, -1, 0) }
            .context(ErrnoSnafu)?;
        let rw_prot_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        unsafe {
            mman::mprotect(addr, size.into(), rw_prot_flags).context(ErrnoSnafu)?;
        }
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            valid_size: size.into(),
            state: MmapState::Mem,
        })
    }

    pub unsafe fn grow(&mut self, size: NonZeroUsize) -> Result<()> {
        let rw_prot_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        self.valid_size += size.get();
        mman::mprotect(self.addr as _, self.valid_size, rw_prot_flags).context(ErrnoSnafu)
    }

    pub fn map_ro(&mut self) -> Result<()> {
        unsafe { mman::mprotect(self.addr as _, self.valid_size, mman::ProtFlags::PROT_READ) }
            .context(ErrnoSnafu)?;
        self.state = MmapState::Ro;
        Ok(())
    }

    pub fn map_rw(&mut self) -> Result<()> {
        #[cfg(target_vendor = "apple")]
        if self.state == MmapState::Rx {
            unsafe { libc::pthread_jit_write_protect_np(0) };
            self.state = MmapState::RwNx;
            return Ok(());
        }
        unsafe {
            mman::mprotect(
                self.addr as _,
                self.valid_size,
                mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE,
            )
        }
        .context(ErrnoSnafu)?;
        if self.state == MmapState::Rx {
            self.state = MmapState::RwNx;
        } else {
            self.state = MmapState::Rw;
        }
        Ok(())
    }

    pub fn map_rx(&mut self) -> Result<()> {
        if self.state != MmapState::RwNx {
            unreachable!("invalid mmap usage")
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
                    self.valid_size,
                    mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_EXEC,
                )
            }
            .context(ErrnoSnafu)?;
        }
        unsafe { clear_icache::clear_icache(self.addr, self.valid_size) }.unwrap();
        self.state = MmapState::Rx;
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
