// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2023 魏志豪.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::{ffi::c_void, mem::MaybeUninit, ptr::NonNull};

use elf::{
    abi::*,
    dynamic::{self, DynamicTable},
    endian::NativeEndian,
    file::{parse_ident, Class, FileHeader},
    parse::ParsingTable,
    relocation::RelaIterator,
    segment::ProgramHeader,
};
use hashbrown::HashMap;
use snafu::{ensure, ResultExt};

use crate::{
    builtin::{wa2x_memory_grow, wa2x_trap, wa2x_type_check},
    module::parse::{METADATA_SYMBOL_NAME, WASM_MAGIC},
    ELFLoaderSnafu, Engine, Error, Module, Result,
};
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

impl Module {
    #[cfg(feature = "std")]
    pub unsafe fn from_elf_file(
        engine: &Engine,
        path: impl AsRef<std::path::Path>,
    ) -> Result<Module> {
        let lib = ELFLibrary::load_library(ELFFile::open(path.as_ref())?)?.unwrap();
        Self::create_module(engine, lib)
    }

    //请确保bytes在module销毁期间都是存在的
    #[cfg(not(feature = "std"))]
    pub unsafe fn from_elf_file(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        let lib = ELFLibrary::load_library(ELFFile {
            file: unsafe { core::mem::transmute(bytes.as_ref()) },
        })?
        .unwrap();
        Self::create_module(engine, lib)
    }

    unsafe fn create_module(engine: &Engine, lib: ELFLibrary) -> Result<Module> {
        let metadata = unsafe {
            let length_ptr = lib
                .get(METADATA_SYMBOL_NAME)
                .ok_or(Box::new(ELFLoaderError {
                    msg: "can not find __wasm".to_owned(),
                }))? as *const u32;
            let meta_ptr = length_ptr.offset(1);
            let magic = *meta_ptr;
            if magic != WASM_MAGIC {
                return Error::unknown_format();
            }
            core::slice::from_raw_parts(meta_ptr as *const u8, *length_ptr as usize)
        };
        let mut metadata = Self::from_wasm_metadata_bytes(engine, metadata)?;
        let base = metadata.offsets.import_funcs.len();
        for (i, funcs) in metadata.funcs.iter_mut().enumerate() {
            let func_index = base + i;
            let name = format!("func{}", func_index);
            if let Some(func_addr) = lib.get(name.as_bytes()) {
                funcs.addr = NonNull::new(func_addr as _).unwrap();
            } else {
                return Err(Box::new(Error::SymbolMissing {
                    symbol: name,
                    msg: "can't resolve internal func",
                }));
            }
        }
        for i in 0..metadata.func_types.len() {
            let a2w_name = format!("wa2xatow{}", i);
            if let Some(func_addr) = unsafe { lib.get(a2w_name.as_bytes()) } {
                metadata
                    .trampoline
                    .a2w
                    .push(Some(NonNull::new(func_addr as _).unwrap()));
            } else {
                metadata.trampoline.a2w.push(None);
            }
            let w2a_name = format!("wa2xwtoa{}", i);
            if let Some(func_addr) = unsafe { lib.get(w2a_name.as_bytes()) } {
                metadata
                    .trampoline
                    .w2a
                    .push(Some(NonNull::new(func_addr as _).unwrap()));
            } else {
                metadata.trampoline.w2a.push(None);
            }
        }
        metadata.offsets.fill_offset();
        Ok(Module {
            inner: Arc::new(ModuleInner {
                engine: engine.clone(),
                library: super::Library::ELFLibrary(lib),
                metadata,
            }),
        })
    }
}

#[derive(Debug)]
#[allow(unused)]
pub struct ELFLibrary {
    elf_memory: ELFMemory,
    hashtab: elf::hash::GnuHashTable<'static, NativeEndian>,
    symtab: elf::symbol::SymbolTable<'static, NativeEndian>,
    strtab: elf::string_table::StringTable<'static>,
}

#[cfg(feature = "mmap")]
struct ELFFile {
    name: String,
    file: std::fs::File,
}

impl ELFFile {
    #[cfg(feature = "std")]
    fn open(lib: &std::path::Path) -> Result<ELFFile> {
        use std::fs::File;

        use crate::IOSnafu;
        let name = lib.file_name().unwrap().to_str().unwrap().to_owned();
        let file = File::open(lib).context(IOSnafu)?;
        Ok(ELFFile { name, file })
    }
}

#[cfg(not(feature = "mmap"))]
struct ELFFile {
    file: &'static [u8],
}

#[derive(Debug)]
struct ELFRelaSection {
    pltrel: &'static [u8],
}

#[allow(unused)]
struct ELFRelro {
    addr: usize,
    len: usize,
}

impl ELFRelro {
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

#[derive(Debug)]
struct ELFMemory {
    memory: *mut u8,
    addr_min: usize,
    len: usize,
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

#[cfg(not(feature = "mmap"))]
impl Drop for ELFMemory {
    fn drop(&mut self) {
        use alloc::alloc::Layout;
        unsafe {
            let layout = Layout::from_size_align_unchecked(self.len, PAGE_SIZE);
            alloc::alloc::dealloc(self.memory, layout);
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

    fn get_unwind_info(&self, phdr: &ProgramHeader) -> Result<usize> {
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
}

#[cfg(feature = "mmap")]
impl ELFMemory {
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
        let len = NonZeroUsize::new(len).unwrap();
        let flags = mman::MapFlags::MAP_PRIVATE;
        let prot = mman::ProtFlags::from_bits(prot as _).unwrap();
        let memory = unsafe {
            mman::mmap(None, len, prot, flags, Some(&file.file), off as _).context(ErrnoSnafu)?
        } as _;
        Ok(ELFMemory {
            memory,
            addr_min,
            len: len.get(),
        })
    }

    #[inline]
    fn load_segment(&self, phdr: &ProgramHeader, file: &ELFFile) -> Result<()> {
        use crate::ErrnoSnafu;
        use core::num::NonZeroUsize;
        use nix::sys::mman;
        //映射的起始地址与结束地址都是页对齐的
        let addr_min = self.addr_min;
        let base = self.memory as usize;
        let this_min = phdr.p_vaddr as usize & MASK;
        let this_max = (phdr.p_vaddr as usize + phdr.p_memsz as usize + PAGE_SIZE - 1) & MASK;
        let this_off = phdr.p_offset as usize & MASK;
        let this_port = mman::ProtFlags::from_bits(phdr.p_flags as _).unwrap();
        let this_len = NonZeroUsize::new(this_max - this_min).unwrap();
        let this_addr = NonZeroUsize::new(this_min - self.addr_min + base).unwrap();
        //将类似bss节的内存区域的值设置为0
        if addr_min != this_min {
            let this_mem = unsafe {
                mman::mmap(
                    Some(this_addr),
                    this_len,
                    this_port,
                    mman::MapFlags::MAP_PRIVATE | mman::MapFlags::MAP_FIXED,
                    Some(&file.file),
                    this_off as _,
                )
                .context(ErrnoSnafu)?
            };
            //将类似bss节的内存区域的值设置为0
            if phdr.p_filesz != phdr.p_memsz {
                let this_mem_slice = unsafe {
                    core::slice::from_raw_parts_mut(this_mem as *mut u8, this_len.into())
                };
                let zero_mem_start = phdr.p_paddr as usize + phdr.p_filesz as usize - this_min;
                let zero_mem_end = zero_mem_start + (phdr.p_memsz - phdr.p_filesz) as usize;
                this_mem_slice[zero_mem_start..zero_mem_end].fill(0);
            }
        }
        Ok(())
    }
}

#[cfg(not(feature = "mmap"))]
impl ELFMemory {
    fn new(
        prot: u32,
        len: usize,
        _off: usize,
        addr_min: usize,
        file: &ELFFile,
    ) -> Result<ELFMemory> {
        let memory = unsafe {
            use alloc::alloc::Layout;
            let layout = Layout::from_size_align(len, PAGE_SIZE).unwrap();
            let memory = alloc::alloc::alloc_zeroed(layout);
            if memory.is_null() {
                alloc::alloc::handle_alloc_error(layout);
            }
            memory
        };
        Ok(ELFMemory {
            memory,
            addr_min,
            len,
        })
    }

    #[inline]
    fn load_segment(&self, phdr: &ProgramHeader, file: &ELFFile) -> Result<()> {
        let addr_min = self.addr_min;
        let memory_slice = self.as_mut_slice();
        let this_min = phdr.p_vaddr as usize - addr_min;
        let this_max = (phdr.p_vaddr + phdr.p_filesz) as usize - addr_min;
        let this_off = phdr.p_offset as usize;
        let this_off_end = (phdr.p_offset + phdr.p_filesz) as usize;
        let this_mem = &mut memory_slice[this_min..this_max];
        this_mem.copy_from_slice(&file.file[this_off..this_off_end]);
        Ok(())
    }
}

impl ELFLibrary {
    //验证elf头
    #[inline(always)]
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

        ensure!(
            ehdr.e_type == ET_DYN,
            ELFLoaderSnafu {
                msg: "need shared object file".to_owned(),
            }
        );
        ensure!(
            ehdr.e_machine == EM_ARCH,
            ELFLoaderSnafu {
                msg: "arch mismatch".to_owned()
            }
        );
        ensure!(
            ehdr.e_phoff != 0,
            ELFLoaderSnafu {
                msg: "elf file does not have phdrs".to_owned(),
            }
        );
        ensure!(
            ehdr.class == E_CLASS,
            ELFLoaderSnafu {
                msg: "class mismatch".to_owned(),
            }
        );
        Ok(())
    }

    //注意传入的字符串的字节序列中最后一位不要是\0,例如"func1\0"，这是不被容许的，这会导致loader找不到符号
    pub fn get(&self, name: &[u8]) -> Option<*const ()> {
        let symbol = self.hashtab.find(name, &self.symtab, &self.strtab).ok();
        if let Some(Some((_, sym))) = symbol {
            return Some(unsafe {
                self.elf_memory
                    .as_mut_ptr()
                    .add(sym.st_value as usize - self.elf_memory.addr_min)
                    as *const ()
            });
        }
        None
    }

    fn relocate(&self, rela_sections: ELFRelaSection, relro: Option<ELFRelro>) -> Result<()> {
        let pltrel = RelaIterator::new(NativeEndian, E_CLASS, rela_sections.pltrel);
        for rela in pltrel {
            let dynsym = self.symtab.get(rela.r_sym as usize).map_err(err_convert)?;
            let name = self
                .strtab
                .get(dynsym.st_name as usize)
                .map_err(err_convert)?;

            let symbol = None;

            let symbol = symbol
                .or_else(|| BUILTINS_SYMBOL_MAP.get(name).copied())
                .ok_or(Box::new(ELFLoaderError {
                    msg: format!("can not relocate symbol {}", name),
                }))?;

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

            match rela.r_type {
                REL_JUMP_SLOT => unsafe { rel_addr.write(symbol as _) },
                _ => {
                    return Err(Box::new(ELFLoaderError {
                        msg: "unsupport rela type".to_owned(),
                    }))
                }
            }
        }

        if let Some(relro) = relro {
            relro.relro()?;
        }

        Ok(())
    }

    fn load_library(file: ELFFile) -> Result<Option<ELFLibrary>> {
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
            #[cfg(feature = "std")]
            fn get_phdrs(&mut self, file: &ELFFile) -> Result<&[u8]> {
                use crate::IOSnafu;
                use core::mem::ManuallyDrop;
                use std::{
                    fs::File,
                    io::Seek,
                    io::{Read, SeekFrom},
                };
                let mut file = &file.file;
                file.read_exact(unsafe { &mut *self.stack.as_mut_ptr() })
                    .context(IOSnafu)?;
                let stack_buf = unsafe { &self.stack.assume_init() };
                let ident_buf = &stack_buf.as_slice()[..EI_NIDENT];
                let tail_buf = &stack_buf.as_slice()[EI_NIDENT..EHDR_SIZE];

                let ident = parse_ident::<NativeEndian>(&ident_buf).map_err(err_convert)?;
                let ehdr = FileHeader::parse_tail(ident, &tail_buf).map_err(err_convert)?;

                ELFLibrary::validate_ehdr(ehdr)?;

                //获取phdrs
                let phdrs_size = (ehdr.e_phentsize * ehdr.e_phnum) as usize;
                let phdr_start = ehdr.e_phoff as usize;
                let phdr_end = phdr_start + phdrs_size;
                let phdrs = if phdr_end > BUF_SIZE {
                    let mut phdrs = &mut self.heap;
                    phdrs.reserve(phdrs_size);
                    unsafe { phdrs.set_len(phdrs_size) };
                    file.seek(SeekFrom::Start(phdr_start as _))
                        .context(IOSnafu)?;
                    file.read_exact(&mut phdrs).context(IOSnafu)?;
                    self.heap.as_slice()
                } else {
                    unsafe { &(&*self.stack.as_ptr())[phdr_start..phdr_end] }
                };
                Ok(phdrs)
            }

            #[cfg(not(feature = "std"))]
            fn get_phdrs(&mut self, mut file: &ELFFile) -> Result<&[u8]> {
                let file = file.file;
                let ident_buf = &file[0..EI_NIDENT];
                let tail_buf = &file[EI_NIDENT..EHDR_SIZE];

                let ident = parse_ident::<NativeEndian>(&ident_buf).map_err(err_convert)?;
                let ehdr = FileHeader::parse_tail(ident, &tail_buf).map_err(err_convert)?;

                ELFLibrary::validate_ehdr(ehdr)?;

                let phdrs_size = (ehdr.e_phentsize * ehdr.e_phnum) as usize;
                let phdrs_off = ehdr.e_phoff as usize;
                let phdrs = &file[phdrs_off..phdrs_off + phdrs_size];
                Ok(phdrs)
            }
        }

        //通常来说ehdr的后面就是phdrs，因此这里假设ehdr后面就是phdrs，会多读8个phdr的大小，若符合假设则可以减少一次系统调用
        #[cfg(feature = "std")]
        let mut buf = Buf {
            stack: MaybeUninit::uninit(),
            heap: Vec::new(),
        };
        #[cfg(not(feature = "std"))]
        let mut buf = Buf;
        let phdrs = buf.get_phdrs(&file)?;

        let phdrs = elf::segment::SegmentTable::new(NativeEndian, E_CLASS, phdrs);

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
        let mut dynamic_end = usize::MAX;
        let mut eh_frame_addr = usize::MAX;
        let mut relro = None;

        for phdr in phdrs {
            match phdr.p_type {
                PT_LOAD => {
                    memory.load_segment(&phdr, &file)?;
                }
                PT_DYNAMIC => {
                    dynamic_start = phdr.p_vaddr as usize - addr_min;
                    dynamic_end = dynamic_start + phdr.p_memsz as usize;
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

        ensure!(
            dynamic_start != usize::MAX,
            ELFLoaderSnafu {
                msg: "elf file does not have dynamic".to_owned(),
            }
        );
        ensure!(
            eh_frame_addr != usize::MAX,
            ELFLoaderSnafu {
                msg: "elf file does not have .eh_frame_hdr section".to_owned(),
            }
        );

        let memory_slice = memory.as_mut_slice();
        let dynamics = DynamicTable::new(
            NativeEndian,
            E_CLASS,
            &memory_slice[dynamic_start..dynamic_end],
        );

        let mut hash_off = usize::MAX;
        let mut symtab_off = usize::MAX;
        let mut strtab_off = usize::MAX;
        let mut strtab_size = usize::MAX;
        let mut pltrel_size = usize::MAX;
        let mut pltrel_off = usize::MAX;

        let mut libs_name_off = Vec::new();

        for dynamic in dynamics.iter() {
            match dynamic.d_tag {
                DT_GNU_HASH => hash_off = dynamic.d_ptr() as usize,
                DT_SYMTAB => symtab_off = dynamic.d_ptr() as usize,
                DT_STRTAB => strtab_off = dynamic.d_ptr() as usize,
                DT_STRSZ => strtab_size = dynamic.d_val() as usize,
                DT_PLTRELSZ => pltrel_size = dynamic.d_val() as usize,
                DT_JMPREL => pltrel_off = dynamic.d_ptr() as usize,
                DT_NEEDED => libs_name_off.push(dynamic.d_val() as usize),
                _ => {}
            }
        }

        //检验elfloader需要使用的节是否都存在
        ensure!(
            hash_off != usize::MAX,
            ELFLoaderSnafu {
                msg: "dynamic section does not have DT_GNU_HASH".to_owned(),
            }
        );
        ensure!(
            symtab_off != usize::MAX,
            ELFLoaderSnafu {
                msg: "dynamic section does not have DT_SYMTAB".to_owned()
            }
        );
        ensure!(
            strtab_off != usize::MAX,
            ELFLoaderSnafu {
                msg: "dynamic section does not have DT_STRTAB".to_owned()
            }
        );
        ensure!(
            strtab_size != usize::MAX,
            ELFLoaderSnafu {
                msg: "dynamic section does not have DT_STRSZ".to_owned()
            }
        );

        hash_off -= addr_min;
        symtab_off -= addr_min;
        strtab_off -= addr_min;
        pltrel_off -= addr_min;

        let strtab_off_end = strtab_off + strtab_size;
        let strtab = elf::string_table::StringTable::new(&memory_slice[strtab_off..strtab_off_end]);

        let rela_sections = ELFRelaSection {
            pltrel: &memory_slice[pltrel_off..pltrel_off + pltrel_size],
        };

        let hashtab =
            elf::hash::GnuHashTable::new(NativeEndian, E_CLASS, &memory_slice[hash_off..])
                .map_err(err_convert)?;
        let symtab =
            elf::symbol::SymbolTable::new(NativeEndian, E_CLASS, &memory_slice[symtab_off..]);

        let cur_elf_lib = ELFLibrary {
            elf_memory: memory,
            hashtab,
            symtab,
            strtab,
        };

        cur_elf_lib.relocate(rela_sections, relro)?;
        Ok(Some(cur_elf_lib))
    }
}

fn err_convert(err: elf::ParseError) -> Box<Error> {
    Box::new(ELFLoaderError {
        msg: format!("{}", err),
    })
}
