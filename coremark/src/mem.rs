use std::num::NonZeroUsize;

use crate::{Store, PAGE_SIZE};
use color_eyre::eyre::ensure;
use color_eyre::Result;

const MAX_MEM: NonZeroUsize = NonZeroUsize::new(8 * 1024 * 1024 * 1024).unwrap();

impl Store {
    #[cfg(unix)]
    pub(crate) fn setup_memory(&mut self, initial: u32) -> Result<*mut u8> {
        use nix::sys::mman;
        let no_flags = mman::ProtFlags::PROT_NONE;
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let map_flags = mman::MapFlags::MAP_ANON | mman::MapFlags::MAP_PRIVATE;
        let size = (initial as usize * PAGE_SIZE).try_into().unwrap();
        let addr = unsafe { mman::mmap(None, MAX_MEM, no_flags, map_flags, -1, 0) }?;
        let addr2 = unsafe {
            mman::mmap(
                Some(NonZeroUsize::new(addr as _).unwrap()),
                size,
                rw_flags,
                map_flags,
                -1,
                0,
            )
        }?;
        ensure!(addr == addr2, "Create Memory failed");
        Ok(addr as _)
    }

    #[cfg(unix)]
    pub(crate) fn grow(&mut self, size: u32) -> u32 {
        use nix::sys::mman;
        let current = self.page_num;
        let new = current + size;
        let size = NonZeroUsize::new(new as usize * PAGE_SIZE).unwrap();
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let map_flags = mman::MapFlags::MAP_ANON | mman::MapFlags::MAP_PRIVATE;
        let addr = NonZeroUsize::new(self.memory_base as usize).unwrap();
        let res = unsafe { mman::mmap(Some(addr), size, rw_flags, map_flags, -1, 0) };
        match res {
            Ok(_) => {
                self.page_num = new;
                current
            }
            Err(e) => {
                eprintln!("Error to grow memory: {e:?}");
                u32::MAX
            }
        }
    }

    #[cfg(windows)]
    pub(crate) fn setup_memory(&mut self, initial: u32) -> Result<*mut u8> {
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::System::Memory;
        let addr = unsafe {
            Memory::VirtualAlloc(
                core::ptr::null(),
                MAX_MEM.into(),
                Memory::MEM_RESERVE,
                Memory::PAGE_READWRITE,
            )
        };
        ensure!(!addr.is_null(), "VirtualAlloc failed: {:?}", unsafe {
            GetLastError()
        });
        let size = initial as usize * PAGE_SIZE;
        let addr2 = unsafe {
            Memory::VirtualAlloc(
                addr,
                size.into(),
                Memory::MEM_COMMIT,
                Memory::PAGE_READWRITE,
            )
        };
        ensure!(!addr2.is_null(), "VirtualAlloc failed: {:?}", unsafe {
            GetLastError()
        });
        ensure!(addr == addr2, "Create Memory failed");
        Ok(addr as _)
    }

    #[cfg(windows)]
    pub(crate) fn grow(&mut self, size: u32) -> u32 {
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::System::Memory;
        let current = self.page_num;
        let new = current + size;
        let size = new as usize * PAGE_SIZE;
        let addr = unsafe {
            Memory::VirtualAlloc(
                self.memory_base as _,
                size,
                Memory::MEM_COMMIT,
                Memory::PAGE_READWRITE,
            )
        };
        if addr.is_null() {
            eprintln!("Error to grow memory: {:?}", unsafe { GetLastError() });
            u32::MAX
        } else {
            self.page_num = new;
            current
        }
    }
}
