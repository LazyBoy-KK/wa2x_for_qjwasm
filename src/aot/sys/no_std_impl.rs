use core::num::NonZeroUsize;

use super::*;
use crate::aot::*;

const ALIGN: usize = 4;

impl MemMap {
    pub fn new(size: NonZeroUsize, code: bool) -> Result<Self> {
        let layout = alloc::alloc::Layout::from_size_align(size.into(), ALIGN).unwrap();
        let addr = unsafe { alloc::alloc::alloc(layout) };
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            state: MemState::Rw,
            code,
        })
    }
    pub fn map_ro(&mut self) -> Result<()> {
        self.state = MemState::Ro;
        Ok(())
    }
    pub fn map_rw(&mut self) -> Result<()> {
        self.state = MemState::Rw;
        Ok(())
    }
    pub fn map_rx(&mut self) -> Result<()> {
        self.state = MemState::Rx;
        Ok(())
    }
}

impl Drop for MemMap {
    fn drop(&mut self) {
        let layout = alloc::alloc::Layout::from_size_align(self.size, ALIGN).unwrap();
        unsafe { alloc::alloc::dealloc(self.addr as *mut u8, layout) }
    }
}
