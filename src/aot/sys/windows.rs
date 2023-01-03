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
        if addr.is_null() {
            Err(Error::Errno {
                source: unsafe { GetLastError() },
            })
        } else {
            Ok(MemMap {
                addr: addr as *const u8,
                size: size.into(),
                state: MemState::Rw,
                code,
            })
        }
    }

    pub fn map_ro(&mut self) -> Result<()> {
        if self.code {
            panic!("Can't map code page to RO")
        }
        let ret = unsafe {
            Memory::VirtualProtect(
                self.addr as _,
                self.size,
                Memory::MEM_COMMIT,
                Memory::PAGE_READONLY,
            )
        };
        if ret == 0 {
            Err(Error::Errno {
                source: unsafe { GetLastError() },
            })
        } else {
            self.state = MemState::Ro;
            Ok(())
        }
    }

    pub fn map_rw(&mut self) -> Result<()> {
        let ret = unsafe {
            Memory::VirtualProtect(
                self.addr as _,
                self.size,
                Memory::MEM_COMMIT,
                Memory::PAGE_READWRITE,
            )
        };
        if ret == 0 {
            Err(Error::Errno {
                source: unsafe { GetLastError() },
            })
        } else {
            self.state = MemState::Rw;
            Ok(())
        }
    }

    pub fn map_rx(mut self) -> Result<()> {
        if !self.code {
            panic!("Can't map data page to RX")
        }
        let ret = unsafe {
            Memory::VirtualProtect(
                self.addr as _,
                self.size,
                Memory::MEM_COMMIT,
                Memory::PAGE_EXECUTE_READ,
            )
        };
        if ret == 0 {
            return Err(Error::Errno {
                source: unsafe { GetLastError() },
            });
        }
        unsafe { clear_icache::clear_icache(self.addr, self.size) }.unwrap();
        self.state = MemState::Rx;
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
