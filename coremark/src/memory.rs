use std::num::NonZeroUsize;

pub const PAGE_SIZE: usize = 2usize.pow(16u32);

use color_eyre::Result;

use crate::engine::Engine;

const MAX_MEM: NonZeroUsize = NonZeroUsize::new(8 * 1024 * 1024 * 1024).unwrap();

impl Engine {
    #[cfg(unix)]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
        use nix::sys::mman;
        let no_flags = mman::ProtFlags::PROT_NONE;
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let map_flags = mman::MapFlags::MAP_ANON | mman::MapFlags::MAP_PRIVATE;
        let size = (initial as usize * PAGE_SIZE).try_into().unwrap();
        let addr = unsafe { mman::mmap(None, MAX_MEM, no_flags, map_flags, -1, 0) }?;
        unsafe { mman::mprotect(addr as _, size, rw_flags) }?;
        Ok(addr as _)
    }

    #[cfg(unix)]
    pub(crate) fn grow(
        &self,
        memory: &mut crate::simple::VMMemoryInstance,
        size: u32,
    ) -> Result<u32> {
        use nix::sys::mman;

        use crate::simple::VMMemoryInstance;
        let current = memory.page_num;
        let new = current + size;
        let size = NonZeroUsize::new(new as usize * PAGE_SIZE).unwrap();
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let map_flags = mman::MapFlags::MAP_ANON | mman::MapFlags::MAP_PRIVATE;
        let addr = NonZeroUsize::new(memory.base as usize).unwrap();
        let res = unsafe { mman::mmap(Some(addr), size, rw_flags, map_flags, -1, 0) }?;
        memory.page_num = new;
        Ok(current)
    }

    #[cfg(windows)]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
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
    pub(crate) fn grow(
        &self,
        memory: &mut crate::simple::VMMemoryInstance,
        size: u32,
    ) -> Result<u32> {
        use color_eyre::eyre::bail;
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
            bail!("Error to grow memory: {:?}", unsafe { GetLastError() })
        } else {
            self.page_num = new;
            Ok(current)
        }
    }
}
