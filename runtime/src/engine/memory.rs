// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2023 魏志豪.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::boxed::Box;
use core::{num::NonZeroUsize, ptr::NonNull, sync::atomic::AtomicBool};

pub const PAGE_SIZE: usize = 2usize.pow(16u32);
#[cfg(feature = "softmmu")]
pub const SOFTMMU_SIZE: usize = 0x10000;

use crate::{engine::Engine, instance::VMMemoryInstance, Error, Result};

#[cfg(target_pointer_width = "64")]
pub const MAX_MEM: NonZeroUsize = NonZeroUsize::new(8 * 1024 * 1024 * 1024).unwrap();

#[cfg(target_pointer_width = "32")]
pub const MAX_MEM: NonZeroUsize = NonZeroUsize::new(1 * 1024 * 1024 * 1024).unwrap();

#[cfg(not(feature = "mmap"))]
extern "C" {
    static mut __wa2x_memory_start: u8;
    static mut __wa2x_memory_end: u8;
}

#[cfg(not(feature = "mmap"))]
// TODO: replace this with once_cell?
static MEM_USED: AtomicBool = AtomicBool::new(false);

impl Engine {
    #[cfg(not(feature = "mmap"))]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
        if MEM_USED.fetch_or(true, core::sync::atomic::Ordering::SeqCst) {
            return Err(Box::new(Error::MemoryOverflow));
        }
        let addr = unsafe { &mut __wa2x_memory_start as *mut u8 };
        let slice = unsafe { core::slice::from_raw_parts_mut(addr, initial as usize * PAGE_SIZE) };
        slice.fill(0);
        Ok(addr)
    }

    #[cfg(not(feature = "mmap"))]
    pub(crate) unsafe fn grow(&self, memory: &VMMemoryInstance, size: u32) -> Result<u32> {
        let current = memory.size();
        let new = match current.checked_add(size) {
            Some(new) => new,
            None => return Error::memory_overflow(),
        };
        let max = if let Some(max) = memory.maximum {
            max.get().min(u16::MAX as u32)
        } else {
            u16::MAX as u32
        };
        if new > max {
            return Error::memory_overflow();
        }
        let size = NonZeroUsize::new(new as usize * PAGE_SIZE).unwrap();
        let wasm_memory_end = &__wa2x_memory_end as *const u8;
        if (size.get() as isize) > wasm_memory_end.offset_from(memory.data_ptr().cast_const()) {
            return Error::memory_overflow();
        }
        memory.set_page_num(new);
        let old_size = current as usize * PAGE_SIZE;
        let slice =
            core::slice::from_raw_parts_mut(memory.data_ptr().add(old_size), size.get() - old_size);
        slice.fill(0);
        Ok(current)
    }

    #[cfg(not(feature = "mmap"))]
    pub(crate) unsafe fn drop_memory(&self, _base: *mut u8, _page_num: u32) {
        MEM_USED.store(false, core::sync::atomic::Ordering::SeqCst)
    }

    #[cfg(all(unix, feature = "mmap"))]
    pub(crate) fn setup_memory(&self, initial: u32) -> Result<*mut u8> {
        use nix::sys::mman;
        use snafu::ResultExt;

        use crate::ErrnoSnafu;

        let no_flags = mman::ProtFlags::PROT_NONE;
        let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
        let map_flags = mman::MapFlags::MAP_ANON | mman::MapFlags::MAP_PRIVATE;
        let size = initial as usize * PAGE_SIZE;
        let mut addr = unsafe {
            mman::mmap_anonymous(None, MAX_MEM, no_flags, map_flags).context(ErrnoSnafu)
        }?;
        // FIXME: TMP hack to allow test softmmu on linux
        #[cfg(feature = "softmmu")]
        {
            let offset = 0x10000 - ((addr as usize) & 0xFFFF);
            addr = unsafe { addr.byte_add(offset) };
        }
        unsafe { mman::mprotect(addr as _, size, rw_flags).context(ErrnoSnafu) }?;
        Ok(addr.as_ptr() as _)
    }

    #[cfg(all(unix, feature = "mmap"))]
    pub(crate) unsafe fn drop_memory(&self, base: *mut u8, _page_num: u32) {
        use nix::sys::mman;
        mman::munmap(NonNull::new(base.cast()).unwrap(), MAX_MEM.get()).unwrap()
    }

    #[cfg(all(unix, feature = "mmap"))]
    pub(crate) unsafe fn grow(&self, memory: &VMMemoryInstance, size: u32) -> Result<u32> {
        use core::ffi::c_void;

        use nix::sys::mman;
        use snafu::ResultExt;

        use crate::ErrnoSnafu;

        let current = memory.size();
        let new = match current.checked_add(size) {
            Some(new) => new,
            None => return Error::memory_overflow(),
        };
        let max = if let Some(max) = memory.maximum() {
            max.get().min(u16::MAX as u32)
        } else {
            u16::MAX as u32
        };
        if new > max {
            return Error::memory_overflow();
        }
        if let Some(size) = NonZeroUsize::new(new as usize * PAGE_SIZE) {
            let rw_flags = mman::ProtFlags::PROT_READ | mman::ProtFlags::PROT_WRITE;
            let addr = NonNull::new(memory.data_ptr()).unwrap();
            mman::mprotect(addr.cast(), size.get(), rw_flags).context(ErrnoSnafu)?;
            memory.set_page_num(new);
        }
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
    pub(crate) unsafe fn grow(&self, memory: &VMMemoryInstance, size: u32) -> Result<u32> {
        use color_eyre::eyre::bail;
        use windows_sys::Win32::{Foundation::GetLastError, System::Memory};
        let current = memory.size();
        let new = match current.checked_add(size) {
            Some(new) => new,
            None => return Error::memory_overflow(),
        };
        let max = if let Some(max) = memory.maximum {
            max.get().min(u16::MAX as u32)
        } else {
            u16::MAX as u32
        };
        if new > max {
            return Error::memory_overflow();
        }
        if let Some(size) = NonZeroUsize::new(new as usize * PAGE_SIZE) {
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
        Ok(current)
    }

    #[cfg(all(windows, feature = "mmap"))]
    pub(crate) unsafe fn drop_memory(&self, base: *mut u8, _page_num: u32) {
        use windows_sys::Win32::{Foundation::GetLastError, System::Memory};

        Memory::VirtualFree(base.cast(), MAX_MEM.get(), Memory::MEM_RELEASE).unwrap()
    }
}
