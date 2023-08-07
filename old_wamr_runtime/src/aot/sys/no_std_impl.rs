use core::num::NonZeroUsize;

use super::*;
use crate::aot::*;

const ALIGN: usize = 4;

impl MemMap {
    pub fn new(size: NonZeroUsize, code: bool) -> Result<Self> {
        let layout = alloc::alloc::Layout::from_size_align(size.into(), ALIGN).unwrap();
        let addr = unsafe { alloc::alloc::alloc(layout) };
        let state = if code { MmapState::RwNx } else { MmapState::Rw };
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            valid_size: size.into(),
            state,
        })
    }
    pub fn new_mem(size: NonZeroUsize) -> Result<Self> {
        let layout = alloc::alloc::Layout::from_size_align(size.into(), ALIGN).unwrap();
        let addr = unsafe { alloc::alloc::alloc(layout) };
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            valid_size: size.into(),
            state: MmapState::Mem,
        })
    }
    pub fn map_ro(&mut self) -> Result<()> {
        self.state = MmapState::Ro;
        Ok(())
    }
    pub fn map_rw(&mut self) -> Result<()> {
        self.state = MmapState::Rw;
        Ok(())
    }
    pub fn map_rx(&mut self) -> Result<()> {
        self.state = MmapState::Rx;
        Ok(())
    }
}

impl Drop for MemMap {
    fn drop(&mut self) {
        let layout = alloc::alloc::Layout::from_size_align(self.size, ALIGN).unwrap();
        unsafe { alloc::alloc::dealloc(self.addr as *mut u8, layout) }
    }
}
