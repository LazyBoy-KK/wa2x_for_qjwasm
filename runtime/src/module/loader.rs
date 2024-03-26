// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2023 魏志豪.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::{ffi::c_void, mem::MaybeUninit, ptr::NonNull, sync::atomic::AtomicBool};

use core::intrinsics::unlikely;
use elf::symbol;
use elf::{
    abi::*,
    endian::NativeEndian,
    file::{parse_ident, Class, FileHeader},
    parse::ParsingTable,
    string_table::StringTable,
};
use hashbrown::HashMap;
use snafu::ResultExt;

extern crate alloc;

use crate::{
    builtin::{wa2x_memory_grow, wa2x_trap, wa2x_type_check},
    module::parse::{LibraryLoader, METADATA_SYMBOL_NAME, WASM_MAGIC},
    ELFLoaderSnafu, Engine, Error, Module, Result,
};

#[cfg(feature = "wasi")]
use crate::wasi::WASI_SYMBOL_MAP;
use alloc::{borrow::ToOwned, boxed::Box, format, string::String, sync::Arc, vec::Vec};
use Error::ELFLoaderError;

use super::{Library, ModuleInner};

//注意修改PAGE_SIZE
#[cfg(target_arch = "aarch64")]
const PAGE_SIZE: usize = 0x10000;
#[cfg(not(target_arch = "aarch64"))]
const PAGE_SIZE: usize = 0x1000;

const MASK: usize = (0 - PAGE_SIZE as isize) as usize;

#[cfg(target_pointer_width = "64")]
const E_CLASS: Class = Class::ELF64;
#[cfg(target_pointer_width = "32")]
const E_CLASS: Class = Class::ELF32;

#[cfg(target_pointer_width = "64")]
type Phdr = elf::segment::Elf64_Phdr;
#[cfg(target_pointer_width = "32")]
type Phdr = elf::segment::Elf32_Phdr;

#[cfg(target_pointer_width = "64")]
type Dyn = elf::dynamic::Elf64_Dyn;
#[cfg(target_pointer_width = "32")]
type Dyn = elf::dynamic::Elf32_Dyn;

#[cfg(target_pointer_width = "64")]
type Rela = elf::relocation::Elf64_Rela;
#[cfg(target_pointer_width = "32")]
type Rela = elf::relocation::Elf32_Rela;

#[cfg(target_pointer_width = "64")]
type Symbol = elf::symbol::Elf64_Sym;
#[cfg(target_pointer_width = "32")]
type Symbol = elf::symbol::Elf32_Sym;

#[cfg(target_pointer_width = "64")]
const REL_MASK: usize = 0xFFFFFFFF;
#[cfg(target_pointer_width = "32")]
const REL_MASK: usize = 0xFF;

#[cfg(target_pointer_width = "64")]
const REL_BIT: usize = 32;
#[cfg(target_pointer_width = "32")]
const REL_BIT: usize = 8;

#[cfg(target_pointer_width = "64")]
const PHDR_SIZE: usize = core::mem::size_of::<elf::segment::Elf64_Phdr>();
#[cfg(target_pointer_width = "32")]
const PHDR_SIZE: usize = core::mem::size_of::<elf::segment::Elf32_Phdr>();

#[cfg(target_pointer_width = "64")]
const EHDR_SIZE: usize = core::mem::size_of::<elf::file::Elf64_Ehdr>();
#[cfg(target_pointer_width = "32")]
const EHDR_SIZE: usize = core::mem::size_of::<elf::file::Elf32_Ehdr>();

#[cfg(feature = "std")]
const BUF_SIZE: usize = EHDR_SIZE + 8 * PHDR_SIZE;

#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "aarch64",
    target_arch = "riscv32",
    target_arch = "riscv64",
    target_arch = "thumb"
)))]
compile_error!("unsupport arch");

extern "C" {
    fn memcpy(dst: *const u8, src: *const u8, size: usize);
    fn memset(ptr: *const u8, val: i32, len: usize);
}

macros::register_function! {
    pub BUILTINS_SYMBOL_MAP = [
        memcpy,
        memset,
        wa2x_trap,
        wa2x_type_check,
        wa2x_memory_grow,
    ]
}

impl LibraryLoader for ELFLibrary {
    fn get_sym(&self, symbol: &str) -> Result<NonNull<c_void>> {
        let symbol = self.get(symbol).ok_or(Box::new(ELFLoaderError {
            msg: format!("Can not find symbol: {}", symbol),
        }))?;
        Ok(unsafe { NonNull::new_unchecked(symbol as _) })
    }
}

impl Module {
    #[cfg(feature = "std")]
    pub unsafe fn from_elf_file(
        engine: &Engine,
        path: impl AsRef<std::path::Path>,
    ) -> Result<Module> {
        let library =
            ELFLibrary::load_library(FileType::Path(path.as_ref().to_str().unwrap()), engine)?;
        Module::load_from_library(engine, Library::ELFLibrary(library))
    }

    pub unsafe fn from_elf_binary(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        let library = ELFLibrary::load_library(FileType::Binary(bytes.as_ref()), engine)?;
        Module::load_from_library(engine, Library::ELFLibrary(library))
    }
}

#[derive(Debug)]
#[allow(unused)]
pub struct ELFLibrary {
    //.gnu.hash
    hashtab: ELFGnuHash,
    //.dynsym
    symtab: *const Symbol,
    //.dynstr
    strtab: elf::string_table::StringTable<'static>,
    // 保存unwind信息,UnwindInfo一定要先于ELFMemory drop,
    // 因为__deregister_frame注销时会使用elf文件中eh_frame的地址
    // 一旦memory被销毁了，访问该地址就会发生段错误
    unwind_info: UnwindInfo,
    //elflibrary在内存中的映射
    elf_memory: ELFMemory,
}

#[cfg(feature = "unwinding")]
#[derive(Debug, Clone)]
pub struct UnwindInfo {
    pub eh_frame_hdr: usize,
    pub text_start: usize,
    pub text_end: usize,
}

#[cfg(not(feature = "unwinding"))]
#[derive(Debug)]
struct UnwindInfo(usize);

impl Drop for UnwindInfo {
    #[cfg(feature = "unwinding")]
    fn drop(&mut self) {
        use eh_finder::EH_FINDER;
        use hashbrown::hash_table::Entry;
        let mut eh_finder = unsafe { EH_FINDER.eh_info.write() };
        if let Entry::Occupied(entry) = eh_finder.entry(
            self.eh_frame_hdr as u64,
            |val| val.eh_frame_hdr == self.eh_frame_hdr,
            UnwindInfo::hasher,
        ) {
            let info = entry.remove();
            core::mem::forget(info.0);
        } else {
            unreachable!();
        };
    }

    #[cfg(all(target_env = "gnu", not(feature = "unwinding")))]
    fn drop(&mut self) {
        extern "C" {
            fn __deregister_frame(begin: *const c_void);
        }
        unsafe { __deregister_frame(self.0 as _) };
    }

    #[cfg(all(not(target_env = "gnu"), not(feature = "unwinding")))]
    fn drop(&mut self) {
        extern "C" {
            fn __deregister_frame(begin: *const c_void);
        }

        let mut current = self.0;
        let mut len = unsafe { core::ptr::read::<u32>(current as *const u32) } as u64;
        current += 4;
        if len == 0xFFFFFFFF {
            len = unsafe { core::ptr::read::<u64>(current as *const u64) };
            current += 8;
        }

        //跳过CIE
        current += len as usize;

        loop {
            let fde = current;
            len = unsafe { core::ptr::read::<u32>(current as *const u32) } as u64;
            current += 4;
            if len == 0xFFFFFFFF {
                len = unsafe { core::ptr::read::<u64>(current as *const u64) };
                current += 8;
            }
            if len == 0 {
                break;
            }
            unsafe { __deregister_frame(fde as _) };
            current += len as usize;
        }
    }
}

impl UnwindInfo {
    #[cfg(all(target_env = "gnu", not(feature = "unwinding")))]
    #[inline]
    unsafe fn register_unwind_info(unwind_info: &UnwindInfo) {
        extern "C" {
            fn __register_frame(begin: *const c_void);
        }
        //在使用libgcc的情况下直接传eh_frame的地址即可
        unsafe { __register_frame(unwind_info.0 as _) };
    }

    #[cfg(all(not(target_env = "gnu"), not(feature = "unwinding")))]
    #[inline]
    unsafe fn register_unwind_info(unwind_info: &UnwindInfo) {
        extern "C" {
            fn __register_frame(begin: *const c_void);
        }

        // 使用libunwind时__register_frame传入的参数只能是单个的fde
        let mut current = unwind_info.0;
        let mut len = core::ptr::read::<u32>(current as *const u32) as u64;
        current += 4;
        if len == 0xFFFFFFFF {
            len = core::ptr::read::<u64>(current as *const u64);
            current += 8;
        }

        //跳过CIE
        current += len as usize;

        loop {
            let fde = current;
            len = core::ptr::read::<u32>(current as *const u32) as u64;
            current += 4;
            if len == 0xFFFFFFFF {
                len = core::ptr::read::<u64>(current as *const u64);
                current += 8;
            }
            if len == 0 {
                break;
            }
            __register_frame(fde as _);
            current += len as usize;
        }
    }

    #[cfg(feature = "unwinding")]
    #[inline]
    unsafe fn register_unwind_info(unwind_info: &UnwindInfo) {
        use eh_finder::EH_FINDER;
        use hashbrown::hash_map::DefaultHashBuilder;

        EH_FINDER.eh_info.write().insert_unique(
            unwind_info.eh_frame_hdr as u64,
            unwind_info.clone(),
            UnwindInfo::hasher,
        );
    }

    #[cfg(feature = "unwinding")]
    //每个unwind_info的eh_frame_hdr都是不同的
    fn hasher(val: &UnwindInfo) -> u64 {
        val.eh_frame_hdr as u64
    }
}

enum Context {
    #[cfg(feature = "std")]
    Fd(std::fs::File),
    Binary(&'static [u8]),
}

struct ELFFile {
    context: Context,
}

impl ELFFile {
    #[inline]
    fn open(lib: FileType, engine: &Engine) -> Result<ELFFile> {
        let elf_file = match lib {
            #[cfg(feature = "std")]
            FileType::Path(path) => {
                use crate::IOSnafu;
                use std::fs::File;

                let file = File::open(path).context(IOSnafu)?;
                ELFFile {
                    context: Context::Fd(file),
                }
            }
            FileType::Binary(bytes) => ELFFile {
                context: Context::Binary(unsafe { core::mem::transmute(bytes) }),
            },
        };
        Ok(elf_file)
    }
}

enum FileType<'a> {
    #[cfg(feature = "std")]
    Path(&'a str),
    Binary(&'a [u8]),
}

#[derive(Debug)]
struct ELFMemory {
    memory: *mut u8,
    addr_min: usize,
    len: usize,
}

#[derive(Debug)]
struct ELFRelaSection {
    pltrel: &'static [Rela],
}

#[allow(unused)]
struct ELFRelro {
    addr: usize,
    len: usize,
}

impl ELFRelro {
    #[inline]
    fn relro(&self) -> Result<()> {
        #[cfg(feature = "mmap")]
        {
            use crate::ErrnoSnafu;
            use nix::sys::mman;
            let end = (self.addr + self.len + PAGE_SIZE - 1) & MASK;
            let start = self.addr & MASK;
            unsafe {
                mman::mprotect(start as _, end - start, mman::ProtFlags::PROT_READ)
                    .context(ErrnoSnafu)?;
            }
        }
        Ok(())
    }
}

#[cfg(not(feature = "mmap"))]
impl Drop for ELFMemory {
    fn drop(&mut self) {
        MEM_USED.store(false, core::sync::atomic::Ordering::SeqCst)
    }
}

#[cfg(feature = "mmap")]
impl Drop for ELFMemory {
    fn drop(&mut self) {
        use nix::sys::mman;
        unsafe {
            mman::munmap(self.memory as _, self.len).unwrap();
        }
    }
}

impl ELFMemory {
    #[inline]
    fn as_mut_ptr(&self) -> *mut u8 {
        self.memory
    }

    #[inline]
    fn as_mut_slice(&self) -> &'static mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.memory, self.len) }
    }

    #[cfg(not(feature = "unwinding"))]
    #[inline]
    fn get_unwind_info(&self, phdr: &Phdr) -> Result<usize> {
        use alloc::string::ToString;
        use gimli::Reader;
        let addr_min = self.addr_min;
        let base = self.memory as usize;
        let eh_frame_hdr_off = phdr.p_vaddr as usize - addr_min;
        let eh_frame_hdr_size = phdr.p_memsz as usize;
        let bases =
            gimli::BaseAddresses::default().set_eh_frame_hdr((eh_frame_hdr_off + base) as _);
        let eh_frame_hdr = gimli::EhFrameHdr::new(
            &self.as_mut_slice()[eh_frame_hdr_off..eh_frame_hdr_off + eh_frame_hdr_size],
            gimli::NativeEndian,
        )
        .parse(&bases, core::mem::size_of::<usize>() as _)
        .map_err(|err| {
            Box::new(ELFLoaderError {
                msg: err.to_string(),
            })
        })?;
        let eh_frame_addr = match eh_frame_hdr.eh_frame_ptr() {
            gimli::Pointer::Direct(x) => x as usize,
            gimli::Pointer::Indirect(x) => unsafe { *(x as *const _) },
        };
        Ok(eh_frame_addr)
    }

    #[cfg(feature = "unwinding")]
    #[inline]
    fn get_unwind_info(&self, phdr: &Phdr) -> Result<usize> {
        let addr_min = self.addr_min;
        let base = self.memory as usize;
        let eh_frame_addr = phdr.p_vaddr as usize - addr_min + base;
        Ok(eh_frame_addr)
    }
}

#[cfg(feature = "mmap")]
impl ELFMemory {
    #[inline]
    fn map_prot(prot: u32) -> nix::sys::mman::ProtFlags {
        use core::intrinsics::likely;
        use nix::sys::mman::ProtFlags;
        let mut prot_flag = ProtFlags::empty();
        if prot & PF_X != 0 {
            prot_flag |= ProtFlags::PROT_EXEC;
        }
        if prot & PF_W != 0 {
            prot_flag |= ProtFlags::PROT_WRITE;
        }
        if likely(prot & PF_R != 0) {
            prot_flag |= ProtFlags::PROT_READ;
        }
        prot_flag
    }

    #[inline]
    fn new(
        prot: u32,
        len: usize,
        off: usize,
        addr_min: usize,
        file: &ELFFile,
    ) -> Result<ELFMemory> {
        use crate::ErrnoSnafu;
        use core::num::NonZeroUsize;
        use nix::sys::mman;
        use std::fs::File;
        let len = NonZeroUsize::new(len).unwrap();
        let memory = match &file.context {
            Context::Fd(file) => unsafe {
                mman::mmap(
                    None,
                    len,
                    ELFMemory::map_prot(prot),
                    mman::MapFlags::MAP_PRIVATE,
                    Some(file),
                    off as _,
                )
                .context(ErrnoSnafu)?
            },
            Context::Binary(_) => unsafe {
                mman::mmap(
                    None,
                    len,
                    mman::ProtFlags::PROT_WRITE,
                    mman::MapFlags::MAP_PRIVATE | mman::MapFlags::MAP_ANON,
                    None::<File>,
                    0,
                )
                .context(ErrnoSnafu)?
            },
        } as _;
        Ok(ELFMemory {
            memory,
            addr_min,
            len: len.get(),
        })
    }

    #[inline]
    fn load_segment(&self, phdr: &Phdr, file: &ELFFile) -> Result<()> {
        use crate::ErrnoSnafu;
        use core::num::NonZeroUsize;
        use nix::sys::mman;

        // 映射的起始地址与结束地址都是页对齐的
        let addr_min = self.addr_min;
        let base = self.memory as usize;
        // addr_min对应memory中的起始
        let this_min = phdr.p_vaddr as usize & MASK - addr_min;
        let this_max =
            (phdr.p_vaddr as usize + phdr.p_memsz as usize + PAGE_SIZE - 1) & MASK - addr_min;
        let this_len = NonZeroUsize::new(this_max - this_min).unwrap();
        let this_port = ELFMemory::map_prot(phdr.p_flags);
        let this_addr = NonZeroUsize::new(this_min + base).unwrap();

        match &file.context {
            Context::Fd(file) => {
                let this_off = phdr.p_offset as usize & MASK;
                // 将类似bss节的内存区域的值设置为0
                if addr_min != this_min {
                    let this_mem = unsafe {
                        mman::mmap(
                            Some(this_addr),
                            this_len,
                            this_port,
                            mman::MapFlags::MAP_PRIVATE | mman::MapFlags::MAP_FIXED,
                            Some(file),
                            this_off as _,
                        )
                        .context(ErrnoSnafu)?
                    };
                    //将类似bss节的内存区域的值设置为0
                    if unlikely(phdr.p_filesz != phdr.p_memsz) {
                        let zero_start = (phdr.p_vaddr + phdr.p_filesz) as usize - addr_min;
                        let zero_end = zero_start + (phdr.p_memsz - phdr.p_filesz) as usize;
                        let zero_mem = &mut self.as_mut_slice()[zero_start..zero_end];
                        zero_mem.fill(0);
                    }
                }
            }
            Context::Binary(file) => {
                let this_off = phdr.p_offset as usize;
                let copy_start = phdr.p_vaddr as usize - addr_min;
                let copy_len = phdr.p_filesz as usize;
                let copy_end = copy_start + copy_len;
                let this_mem = &mut self.as_mut_slice()[copy_start..copy_end];
                this_mem.copy_from_slice(&file[this_off..this_off + copy_len]);
                unsafe {
                    mman::mprotect(this_addr.get() as _, this_len.get(), this_port)
                        .context(ErrnoSnafu)?
                }
            }
        }
        Ok(())
    }
}

#[cfg(not(feature = "mmap"))]
static MEM_USED: AtomicBool = AtomicBool::new(false);

#[cfg(not(feature = "mmap"))]
impl ELFMemory {
    #[inline]
    fn new(
        prot: u32,
        len: usize,
        _off: usize,
        addr_min: usize,
        file: &ELFFile,
    ) -> Result<ELFMemory> {
        extern "C" {
            static mut __elfloader_memory_start: u8;
            static mut __elfloader_memory_end: u8;
        }

        if unlikely(MEM_USED.fetch_or(true, core::sync::atomic::Ordering::SeqCst)) {
            return elfloader_error("elfloader memory has been used");
        }

        let max_len = unsafe {
            &__elfloader_memory_end as *const u8 as isize
                - &__elfloader_memory_start as *const u8 as isize
        };

        if unlikely(max_len < len as isize) {
            return elfloader_error("elfloader memory overflow");
        }

        let memory = unsafe { &mut __elfloader_memory_start as *mut u8 };
        Ok(ELFMemory {
            memory,
            addr_min,
            len,
        })
    }

    #[inline]
    fn load_segment(&self, phdr: &Phdr, file: &mut ELFFile) -> Result<()> {
        let addr_min = self.addr_min;
        let memory_slice = self.as_mut_slice();
        let this_min = phdr.p_vaddr as usize - addr_min;
        let this_max = (phdr.p_vaddr + phdr.p_filesz) as usize - addr_min;
        let this_off = phdr.p_offset as usize;
        let this_off_end = (phdr.p_offset + phdr.p_filesz) as usize;
        let this_mem = &mut memory_slice[this_min..this_max];
        match &mut file.context {
            #[cfg(feature = "std")]
            Context::Fd(file) => {
                use crate::IOSnafu;
                use std::io::{Read, Seek, SeekFrom};
                file.seek(SeekFrom::Start(this_off.try_into().unwrap()))
                    .context(IOSnafu)?;
                file.read_exact(this_mem).context(IOSnafu)?;
            }
            Context::Binary(file) => {
                this_mem.copy_from_slice(&file[this_off..this_off_end]);
            }
        }
        //将类似bss节的内存区域的值设置为0
        if unlikely(phdr.p_filesz != phdr.p_memsz) {
            let zero_start = this_max;
            let zero_end = zero_start + (phdr.p_memsz - phdr.p_filesz) as usize;
            let zero_mem = &mut memory_slice[zero_start..zero_end];
            zero_mem.fill(0);
        }
        Ok(())
    }
}

#[derive(Debug)]
struct ELFGnuHash {
    //不使用bloom，因此也就不保存bloom的信息
    nbucket: u32,
    table_start_idx: u32,
    buckets: *const u32,
    chains: *const u32,
}

impl ELFGnuHash {
    #[inline]
    unsafe fn parse(ptr: *const u8) -> ELFGnuHash {
        struct Reader {
            ptr: *const u8,
        }

        impl Reader {
            #[inline]
            fn new(ptr: *const u8) -> Reader {
                Reader { ptr }
            }

            #[inline]
            unsafe fn read<T>(&mut self) -> T {
                let value = self.ptr.cast::<T>().read();
                self.ptr = self.ptr.add(core::mem::size_of::<T>());
                value
            }

            #[inline]
            //字节为单位
            unsafe fn add(&mut self, count: usize) {
                self.ptr = self.ptr.add(count);
            }

            #[inline]
            fn as_ptr(&self) -> *const u8 {
                self.ptr
            }
        }

        let mut reader = Reader::new(ptr);

        let nbucket: u32 = reader.read();
        let table_start_idx: u32 = reader.read();
        let nbloom: u32 = reader.read();
        reader.add(4);
        let bloom_size = nbloom as usize * core::mem::size_of::<usize>();
        reader.add(bloom_size);
        let buckets = reader.as_ptr() as _;
        reader.add(nbucket as usize * core::mem::size_of::<u32>());
        let chains = reader.as_ptr() as _;
        ELFGnuHash {
            nbucket,
            table_start_idx,
            buckets,
            chains,
        }
    }

    #[inline]
    fn gnu_hash(name: &[u8]) -> u32 {
        let mut hash = 5381u32;
        for byte in name {
            hash = hash.wrapping_mul(33).wrapping_add(u32::from(*byte));
        }
        hash
    }

    unsafe fn find(
        &self,
        name: &[u8],
        symtab: *const Symbol,
        strtab: &StringTable<'static>,
    ) -> Option<Symbol> {
        let hash = ELFGnuHash::gnu_hash(name);
        let table_start_idx = self.table_start_idx as usize;
        let chain_start_idx = self
            .buckets
            .add((hash as usize) % self.nbucket as usize)
            .read() as usize;
        if unlikely(chain_start_idx == 0) {
            return None;
        }

        let mut cur_chain = self.chains.add(chain_start_idx - table_start_idx);
        let mut cur_symbol_ptr = symtab.add(chain_start_idx);
        loop {
            let chain_hash = cur_chain.read();
            if hash | 1 == chain_hash | 1 {
                let cur_symbol = cur_symbol_ptr.read();
                let sym_name = strtab.get_raw(cur_symbol.st_name as usize).unwrap();
                if sym_name == name {
                    return Some(cur_symbol);
                }
            }
            if unlikely(chain_hash & 1 != 0) {
                break;
            }
            cur_chain = cur_chain.add(1);
            cur_symbol_ptr = cur_symbol_ptr.add(1);
        }
        None
    }
}

impl ELFLibrary {
    //验证elf头
    #[inline]
    fn validate_ehdr(ehdr: FileHeader<NativeEndian>) -> Result<()> {
        #[cfg(target_arch = "x86_64")]
        const EM_ARCH: u16 = EM_X86_64;
        #[cfg(target_arch = "x86")]
        const EM_ARCH: u16 = EM_386;
        #[cfg(target_arch = "aarch64")]
        const EM_ARCH: u16 = EM_AARCH64;
        #[cfg(target_arch = "thumb")]
        const EM_ARCH: u16 = EM_ARM;
        #[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
        const EM_ARCH: u16 = EM_RISCV;

        if unlikely(ehdr.e_type != ET_DYN) {
            return elfloader_error("need shared object file");
        }

        if unlikely(ehdr.e_machine != EM_ARCH) {
            return elfloader_error("arch mismatch");
        }

        if unlikely(ehdr.e_phoff == 0) {
            return elfloader_error("elf file does not have phdrs");
        }

        if unlikely(ehdr.class != E_CLASS) {
            return elfloader_error("class mismatch");
        }

        Ok(())
    }

    fn get(&self, name: &str) -> Option<*const ()> {
        let bytes = name.as_bytes();
        let name = if *bytes.last().unwrap() == 0 {
            &bytes[..bytes.len() - 1]
        } else {
            bytes
        };
        let symbol = unsafe { self.hashtab.find(name, self.symtab, &self.strtab) };
        if let Some(sym) = symbol {
            return Some(unsafe {
                self.elf_memory
                    .as_mut_ptr()
                    .add(sym.st_value as usize - self.elf_memory.addr_min)
                    as *const ()
            });
        }
        None
    }

    #[inline]
    fn relocate(&self, rela_sections: ELFRelaSection, relro: Option<ELFRelro>) -> Result<()> {
        let pltrel = rela_sections.pltrel;
        for rela in pltrel {
            let r_type = rela.r_info as usize & REL_MASK;
            let r_sym = rela.r_info as usize >> REL_BIT;
            let dynsym = unsafe { self.symtab.add(r_sym).read() };
            let name = self
                .strtab
                .get(dynsym.st_name as usize)
                .map_err(err_convert)?;

            //TODO:使用plt_import来开关对wasi_symbol_map的查找？
            #[cfg(feature = "wasi")]
            let symbol = if let Some(func_name) = name.strip_prefix("wasi_snapshot_preview1.") {
                WASI_SYMBOL_MAP.get(func_name)
            } else {
                None
            };

            #[cfg(not(feature = "wasi"))]
            let symbol = None;

            #[cold]
            #[inline(never)]
            fn relocate_error(name: &str) -> Result<()> {
                Err(Box::new(ELFLoaderError {
                    msg: format!("can not relocate symbol {}", name),
                }))
            }

            let symbol = symbol.or(BUILTINS_SYMBOL_MAP.get(name));
            let symbol = match symbol {
                Some(sym) => sym,
                None => {
                    return relocate_error(name);
                }
            };

            let rel_addr = unsafe {
                self.elf_memory
                    .as_mut_ptr()
                    .add(rela.r_offset as usize - self.elf_memory.addr_min)
                    as *mut usize
            };

            #[cfg(target_arch = "x86_64")]
            const REL_JUMP_SLOT: u32 = R_X86_64_JUMP_SLOT;
            #[cfg(target_arch = "x86")]
            const REL_JUMP_SLOT: u32 = R_X86_64_JUMP_SLOT;
            #[cfg(target_arch = "aarch64")]
            const REL_JUMP_SLOT: u32 = R_AARCH64_JUMP_SLOT;
            #[cfg(target_arch = "thumb")]
            const REL_JUMP_SLOT: u32 = R_ARM_JUMP_SLOT;
            #[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
            const REL_JUMP_SLOT: u32 = R_RISCV_JUMP_SLOT;

            match r_type as _ {
                REL_JUMP_SLOT => unsafe { rel_addr.write(*symbol as _) },
                _ => {
                    return elfloader_error("unsupport rela type");
                }
            }
        }

        if let Some(relro) = relro {
            relro.relro()?;
        }

        Ok(())
    }

    fn load_library(lib: FileType, engine: &Engine) -> Result<ELFLibrary> {
        use core::mem::MaybeUninit;
        use core::num::NonZeroUsize;

        #[cfg(feature = "std")]
        struct Buf {
            stack: MaybeUninit<[u8; BUF_SIZE]>,
            heap: Vec<u8>,
        }

        #[cfg(not(feature = "std"))]
        struct Buf;

        impl Buf {
            #[inline]
            fn get_phdrs(&mut self, file: &mut ELFFile) -> Result<&[Phdr]> {
                let phdrs = match &mut file.context {
                    #[cfg(feature = "std")]
                    Context::Fd(file) => {
                        use crate::IOSnafu;
                        use core::mem::ManuallyDrop;
                        use std::{
                            fs::File,
                            io::Seek,
                            io::{Read, SeekFrom},
                        };

                        let stack_buf = unsafe { &mut *self.stack.as_mut_ptr() };
                        file.read_exact(stack_buf).context(IOSnafu)?;
                        let ident_buf = &stack_buf.as_slice()[..EI_NIDENT];
                        let tail_buf = &stack_buf.as_slice()[EI_NIDENT..EHDR_SIZE];

                        let ident = parse_ident::<NativeEndian>(&ident_buf).map_err(err_convert)?;
                        let ehdr = FileHeader::parse_tail(ident, &tail_buf).map_err(err_convert)?;

                        ELFLibrary::validate_ehdr(ehdr)?;

                        //获取phdrs
                        let phdrs_num = ehdr.e_phnum as usize;
                        let phdrs_size = (ehdr.e_phentsize * ehdr.e_phnum) as usize;
                        let phdr_start = ehdr.e_phoff as usize;
                        let phdr_end = phdr_start + phdrs_size;
                        let phdrs = if phdr_end > BUF_SIZE {
                            self.heap.reserve(phdrs_size);
                            unsafe { self.heap.set_len(phdrs_size) };
                            file.seek(SeekFrom::Start(phdr_start as _))
                                .context(IOSnafu)?;
                            file.read_exact(&mut self.heap).context(IOSnafu)?;
                            unsafe {
                                core::slice::from_raw_parts(self.heap.as_ptr() as _, phdrs_num)
                            }
                        } else {
                            unsafe {
                                let ptr = self.stack.as_ptr() as *const u8;
                                core::slice::from_raw_parts(ptr.add(phdr_start) as _, phdrs_num)
                            }
                        };
                        phdrs
                    }
                    Context::Binary(file) => {
                        let ident_buf = &file[0..EI_NIDENT];
                        let tail_buf = &file[EI_NIDENT..EHDR_SIZE];

                        let ident = parse_ident::<NativeEndian>(&ident_buf).map_err(err_convert)?;
                        let ehdr = FileHeader::parse_tail(ident, &tail_buf).map_err(err_convert)?;

                        ELFLibrary::validate_ehdr(ehdr)?;

                        let phdrs_size = (ehdr.e_phentsize * ehdr.e_phnum) as usize;
                        let phdrs_num = ehdr.e_phnum as usize;
                        let phdrs_off = ehdr.e_phoff as usize;
                        let phdrs = unsafe {
                            core::slice::from_raw_parts(
                                file.as_ptr().add(phdrs_off) as _,
                                phdrs_num,
                            )
                        };
                        phdrs
                    }
                };
                Ok(phdrs)
            }
        }

        let mut file = ELFFile::open(lib, engine)?;

        //通常来说ehdr的后面就是phdrs，因此这里假设ehdr后面就是phdrs，会多读8个phdr的大小，若符合假设则可以减少一次系统调用
        #[cfg(feature = "std")]
        let mut buf = Buf {
            stack: MaybeUninit::uninit(),
            heap: Vec::new(),
        };
        #[cfg(not(feature = "std"))]
        let mut buf = Buf;
        let phdrs = buf.get_phdrs(&mut file)?;

        let mut addr_min = usize::MAX;
        let mut addr_max = 0;
        let mut addr_min_off = 0;
        let mut addr_min_prot = 0;

        for phdr in phdrs {
            if phdr.p_type == PT_LOAD {
                let addr_start = phdr.p_vaddr as usize;
                let addr_end = (phdr.p_vaddr + phdr.p_memsz) as usize;
                if addr_start < addr_min {
                    addr_min = addr_start;
                    addr_min_off = phdr.p_offset as usize;
                    addr_min_prot = phdr.p_flags;
                }
                if addr_end > addr_max {
                    addr_max = addr_end;
                }
            }
        }

        addr_max += PAGE_SIZE - 1;
        addr_max &= MASK;
        addr_min &= MASK as usize;
        addr_min_off &= MASK;

        let len = addr_max - addr_min;
        let memory = ELFMemory::new(addr_min_prot, len, addr_min_off, addr_min, &file)?;

        let base = memory.memory as usize;

        let mut dynamic_start = usize::MAX;
        let mut dynamic_len = 0;
        let mut eh_frame_addr = usize::MAX;
        let mut relro = None;
        #[cfg(feature = "unwinding")]
        let mut text_start = usize::MAX;
        #[cfg(feature = "unwinding")]
        let mut text_end = usize::MAX;

        for phdr in phdrs {
            match phdr.p_type {
                PT_LOAD => {
                    memory.load_segment(&phdr, &mut file)?;
                    #[cfg(feature = "unwinding")]
                    {
                        if phdr.p_flags & PF_X != 0 {
                            let this_min = phdr.p_vaddr as usize - addr_min;
                            let this_max = (phdr.p_vaddr + phdr.p_filesz) as usize - addr_min;
                            text_start = this_min + base;
                            text_end = this_max + base;
                        }
                    }
                }
                PT_DYNAMIC => {
                    dynamic_start = phdr.p_vaddr as usize - addr_min;
                    dynamic_len = phdr.p_memsz as usize / core::mem::size_of::<Dyn>();
                }
                PT_GNU_EH_FRAME => {
                    eh_frame_addr = memory.get_unwind_info(&phdr)?;
                }
                PT_GNU_RELRO => {
                    relro = Some(ELFRelro {
                        addr: base + phdr.p_vaddr as usize - addr_min,
                        len: phdr.p_memsz as usize,
                    })
                }
                _ => {}
            }
        }

        if unlikely(dynamic_start == usize::MAX || dynamic_len == 0) {
            return elfloader_error("elf file does not have dynamic");
        }

        if unlikely(eh_frame_addr == usize::MAX) {
            return elfloader_error("elf file does not have .eh_frame_hdr section");
        }

        #[cfg(feature = "unwinding")]
        if unlikely(text_start == usize::MAX || text_start == text_end) {
            return elfloader_error("can not find .text start");
        }

        #[cfg(not(feature = "unwinding"))]
        let unwind_info = UnwindInfo(eh_frame_addr);

        #[cfg(feature = "unwinding")]
        let unwind_info = UnwindInfo {
            eh_frame_hdr: eh_frame_addr,
            text_start,
            text_end,
        };

        let memory_slice = memory.as_mut_slice();
        let memory_ptr = memory.as_mut_ptr();
        let dynamics = unsafe {
            core::slice::from_raw_parts(
                memory.as_mut_ptr().add(dynamic_start) as *const Dyn,
                dynamic_len,
            )
        };

        let mut hash_off = usize::MAX;
        let mut symtab_off = usize::MAX;
        let mut strtab_off = usize::MAX;
        let mut strtab_size = usize::MAX;
        let mut pltrel_size = usize::MAX;
        let mut pltrel_off = usize::MAX;
        let mut is_rel = true;

        for dynamic in dynamics {
            match dynamic.d_tag {
                DT_GNU_HASH => hash_off = dynamic.d_un as usize,
                DT_SYMTAB => symtab_off = dynamic.d_un as usize,
                DT_STRTAB => strtab_off = dynamic.d_un as usize,
                DT_STRSZ => strtab_size = dynamic.d_un as usize,
                DT_PLTRELSZ => pltrel_size = dynamic.d_un as usize,
                DT_JMPREL => pltrel_off = dynamic.d_un as usize,
                DT_PLTREL => is_rel = dynamic.d_un == DT_REL as u64,
                _ => {}
            }
        }

        //检验elfloader需要使用的节是否都存在
        if unlikely(hash_off == usize::MAX) {
            return elfloader_error("dynamic section does not have DT_GNU_HASH");
        }

        if unlikely(symtab_off == usize::MAX) {
            return elfloader_error("dynamic section does not have DT_SYMTAB");
        }

        if unlikely(strtab_off == usize::MAX) {
            return elfloader_error("dynamic section does not have DT_STRTAB");
        }

        if unlikely(strtab_size == usize::MAX) {
            return elfloader_error("dynamic section does not have DT_STRSZ");
        }

        if unlikely(is_rel) {
            return elfloader_error("unsupport rel");
        }

        hash_off -= addr_min;
        symtab_off -= addr_min;
        strtab_off -= addr_min;
        pltrel_off -= addr_min;

        let strtab_off_end = strtab_off + strtab_size;
        let strtab = elf::string_table::StringTable::new(&memory_slice[strtab_off..strtab_off_end]);

        let rela_sections = ELFRelaSection {
            pltrel: unsafe {
                core::slice::from_raw_parts(
                    memory.as_mut_ptr().add(pltrel_off) as _,
                    pltrel_size / core::mem::size_of::<Rela>(),
                )
            },
        };

        let hashtab = unsafe { ELFGnuHash::parse(memory_ptr.add(hash_off)) };
        let symtab = unsafe { memory_ptr.add(symtab_off) as _ };

        unsafe { UnwindInfo::register_unwind_info(&unwind_info) };

        let elf_lib = ELFLibrary {
            elf_memory: memory,
            hashtab,
            symtab,
            strtab,
            unwind_info,
        };

        elf_lib.relocate(rela_sections, relro)?;
        Ok(elf_lib)
    }
}

#[cfg(feature = "unwinding")]
pub(crate) mod eh_finder {

    use super::{ELFLibrary, UnwindInfo};
    use alloc::sync::Arc;
    use hashbrown::HashTable;
    use spin::RwLock;
    use unwinding::custom_eh_frame_finder::{EhFrameFinder, FrameInfo, FrameInfoKind};

    pub(crate) static mut EH_FINDER: EhFinder = EhFinder::new();

    pub(crate) struct EhFinder {
        pub eh_info: RwLock<HashTable<UnwindInfo>>,
    }

    impl EhFinder {
        const fn new() -> EhFinder {
            EhFinder {
                eh_info: RwLock::new(HashTable::new()),
            }
        }
    }

    unsafe impl EhFrameFinder for EhFinder {
        fn find(&self, pc: usize) -> Option<FrameInfo> {
            let unwind_info = self.eh_info.read();
            for eh_frame_info in &*unwind_info {
                let text_start = eh_frame_info.text_start;
                let text_end = eh_frame_info.text_end;
                let eh_frame_hdr = eh_frame_info.eh_frame_hdr;
                if (text_start..text_end).contains(&pc) {
                    return Some(FrameInfo {
                        text_base: Some(text_start),
                        kind: FrameInfoKind::EhFrameHdr(eh_frame_hdr),
                    });
                }
            }
            None
        }
    }
}

#[cold]
#[inline(never)]
fn elfloader_error<T>(err: &str) -> Result<T> {
    Err(Box::new(ELFLoaderError {
        msg: err.to_owned(),
    }))
}

#[cold]
#[inline(never)]
fn err_convert(err: elf::ParseError) -> Box<Error> {
    Box::new(ELFLoaderError {
        msg: format!("{}", err),
    })
}
