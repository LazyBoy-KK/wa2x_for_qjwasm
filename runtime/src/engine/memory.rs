// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::num::NonZeroUsize;

pub const PAGE_SIZE: usize = 2usize.pow(16u32);

use crate::{engine::Engine, instance::VMMemoryInstance, Error, Result};

#[cfg(target_pointer_width = "64")]
const MAX_MEM: NonZeroUsize = NonZeroUsize::new(8 * 1024 * 1024 * 1024).unwrap();

impl Engine {
    #[cfg(not(feature = "mmap"))]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
        Err(Error::Unknown)
    }

    #[cfg(not(feature = "mmap"))]
    pub(crate) unsafe fn grow(&self, memory: &VMMemoryInstance, size: u32) -> Result<u32> {
        Err(Error::Unknown)
    }

    #[cfg(not(feature = "mmap"))]
    pub(crate) unsafe fn drop_memory(&self, memory: &VMMemoryInstance) {
        Err(Error::Unknown)
    }

    #[cfg(all(unix, feature = "mmap"))]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
        use std::fs::File;

        use nix::sys::mman;
        use snafu::ResultExt;

        use crate::ErrnoSnafu;

        let no_flags = mman::ProtFlags::PROT_NONE;
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let map_flags = mman::MapFlags::MAP_ANON | mman::MapFlags::MAP_PRIVATE;
        let size = (initial as usize * PAGE_SIZE).try_into().unwrap();
        let addr = unsafe {
            mman::mmap(None, MAX_MEM, no_flags, map_flags, None::<File>, 0).context(ErrnoSnafu)
        }?;
        unsafe { mman::mprotect(addr as _, size, rw_flags).context(ErrnoSnafu) }?;
        Ok(addr as _)
    }

    #[cfg(all(unix, feature = "mmap"))]
    pub(crate) unsafe fn drop_memory(&self, memory: &VMMemoryInstance) {
        use nix::sys::mman;

        unsafe { mman::munmap(memory.data_ptr().cast(), MAX_MEM.get()).unwrap() }
    }

    #[cfg(all(unix, feature = "mmap"))]
    pub(crate) unsafe fn grow(&self, memory: &VMMemoryInstance, size: u32) -> Result<u32> {
        use core::ffi::c_void;
        use std::fs::File;

        use nix::sys::mman;
        use snafu::ResultExt;

        use crate::ErrnoSnafu;

        let current = memory.size();
        let new = match current.checked_add(size) {
            Some(new) => new,
            None => return Error::memory_overflow(),
        };
        if let Some(max) = memory.maximum {
            if new > max.get() {
                return Error::memory_overflow();
            }
        }
        let size = NonZeroUsize::new(new as usize * PAGE_SIZE).unwrap();
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let addr = NonZeroUsize::new(memory.data_ptr() as usize).unwrap();
        unsafe {
            mman::mprotect(addr.get() as *mut c_void, size.get(), rw_flags).context(ErrnoSnafu)
        }?;
        unsafe { memory.set_page_num(new) };
        Ok(current)
    }

    #[cfg(all(windows, feature = "mmap"))]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
        use windows_sys::Win32::{Foundation::GetLastError, System::Memory};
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

    #[cfg(all(windows, feature = "mmap"))]
    pub(crate) fn grow(&self, memory: &VMMemoryInstance, size: u32) -> Result<u32> {
        use color_eyre::eyre::bail;
        use windows_sys::Win32::{Foundation::GetLastError, System::Memory};
        let current = memory.size();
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
            unsafe { memory.set_page_num(new) };
            Ok(current)
        }
    }

    #[cfg(all(windows, feature = "mmap"))]
    pub(crate) unsafe fn drop_memory(&self, memory: &VMMemoryInstance) {
        use windows_sys::Win32::{Foundation::GetLastError, System::Memory};

        unsafe {
            Memory::VirtualFree(memory.data_ptr().cast(), MAX_MEM.get(), Memory::MEM_RELEASE)
                .unwrap()
        }
    }
}
