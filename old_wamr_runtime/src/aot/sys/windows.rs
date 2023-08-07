use core::num::NonZeroUsize;

use super::*;
use crate::aot::*;

use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::System::Memory;

impl MemMap {
    pub fn new(size: NonZeroUsize, code: bool) -> Result<Self> {
        let addr = unsafe {
            Memory::VirtualAlloc(
                core::ptr::null(),
                size.into(),
                Memory::MEM_COMMIT,
                Memory::PAGE_READWRITE,
            )
        };
        let state = if code { MmapState::RwNx } else { MmapState::Rw };
        if addr.is_null() {
            Err(Error::Errno {
                code: unsafe { GetLastError() },
            })
        } else {
            Ok(MemMap {
                addr: addr as *const u8,
                size: size.into(),
                valid_size: size.into(),
                state,
            })
        }
    }

    pub fn new_mem(size: NonZeroUsize) -> Result<Self> {
        let addr = unsafe {
            Memory::VirtualAlloc(
                core::ptr::null(),
                WASM_MEM_GUARD_SIZE.into(),
                Memory::MEM_RESERVE,
                Memory::PAGE_READWRITE,
            )
        };
        if addr.is_null() {
            return Err(Error::Errno {
                code: unsafe { GetLastError() },
            });
        }
        let addr = unsafe {
            Memory::VirtualAlloc(
                addr,
                size.into(),
                Memory::MEM_COMMIT,
                Memory::PAGE_READWRITE,
            )
        };
        if addr.is_null() {
            return Err(Error::Errno {
                code: unsafe { GetLastError() },
            });
        }
        Ok(MemMap {
            addr: addr as *const u8,
            size: size.into(),
            valid_size: size.into(),
            state: MmapState::Mem,
        })
    }

    pub unsafe fn grow(&mut self, size: NonZeroUsize) -> Result<()> {
        self.valid_size += size.get();
        let addr = unsafe {
            Memory::VirtualAlloc(
                self.addr as _,
                self.valid_size,
                Memory::MEM_COMMIT,
                Memory::PAGE_READWRITE,
            )
        };
        if addr.is_null() {
            return Err(Error::Errno {
                code: unsafe { GetLastError() },
            });
        } else {
            Ok(())
        }
    }

    pub fn map_ro(&mut self) -> Result<()> {
        let ret = unsafe {
            let mut old_prot = Memory::PAGE_READONLY;
            Memory::VirtualProtect(
                self.addr as _,
                self.size,
                Memory::PAGE_READONLY,
                &mut old_prot
            )
        };
        if ret == 0 {
            Err(Error::Errno {
                code: unsafe { GetLastError() },
            })
        } else {
            self.state = MmapState::Ro;
            Ok(())
        }
    }

    pub fn map_rw(&mut self) -> Result<()> {
        let ret = unsafe {
            let mut old_prot = Memory::PAGE_READONLY;
            Memory::VirtualProtect(
                self.addr as _,
                self.size,
                Memory::PAGE_READWRITE,
                &mut old_prot
            )
        };
        if ret == 0 {
            Err(Error::Errno {
                code: unsafe { GetLastError() },
            })
        } else {
            self.state = MmapState::Rw;
            Ok(())
        }
    }

    pub fn map_rx(&mut self) -> Result<()> {
        let ret = unsafe {
            let mut old_prot = Memory::PAGE_READONLY;
            Memory::VirtualProtect(
                self.addr as _,
                self.size,
                Memory::PAGE_EXECUTE_READ,
                &mut old_prot
            )
        };
        if ret == 0 {
            return Err(Error::Errno {
                code: unsafe { GetLastError() },
            });
        }
        unsafe { clear_icache::clear_icache(self.addr, self.size) }.unwrap();
        self.state = MmapState::Rx;
        Ok(())
    }
}

impl Drop for MemMap {
    fn drop(&mut self) {
        unsafe {
            Memory::VirtualFree(self.addr as _, self.size, Memory::MEM_DECOMMIT);
        }
    }
}
