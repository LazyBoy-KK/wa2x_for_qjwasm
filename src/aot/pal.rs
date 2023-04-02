use core::fmt::Debug;
use core::num::NonZeroUsize;

use snafu::OptionExt;

use super::*;

#[derive(Debug, Clone, Copy)]
pub enum RelocTargetAddr {
    /// Address of function in AOT code
    AotSym(usize),
    /// Index of native symbol
    NativeSym(usize),
}

pub trait AOTReloc {
    fn plt_table_size(&self) -> usize;
    fn get_native_symbol_index(&self, name: &str) -> Option<usize>;
    fn init_plt_table(&self, plt: &mut [u8]) -> Result<()>;
    fn apply_relocation(
        &mut self,
        code: &mut [u8],
        reloc: &AOTRelocation,
        addr: RelocTargetAddr,
        symbol: &str,
    ) -> Result<()>;
}

pub trait AOTRead {
    fn pos(&self) -> usize;
    fn is_empty(&mut self) -> Result<bool>;
    fn read<T: EndianRead>(&mut self) -> Result<T>;
    fn skip(&mut self, count: usize) -> Result<()>;
    fn read_exact(&mut self, len: usize) -> Result<Vec<u8>>;
    fn read_string(&mut self) -> Result<String> {
        let len = self.read::<u16>()?;
        let pos = self.pos();
        let string = self.read_exact(len as usize)?;
        String::from_utf8(string).with_context(|_| UTF8Snafu { len, pos })
    }
    fn read_to_mmap(&mut self, len: NonZeroUsize, extra: usize, code: bool) -> Result<MemMap>;
    fn align<T>(&mut self) -> Result<()> {
        let pos = self.pos();
        let align = size_of::<T>();
        let offset = (align - (pos as usize % align)) % align;
        self.skip(offset)
    }
}

pub trait EndianRead {
    fn from_le_slice(bytes: &[u8]) -> StdResult<Self, core::array::TryFromSliceError>
    where
        Self: Sized;
}

macro_rules! impl_EndianRead_for_ints (( $($int:ident),* ) => {
    $(
        impl EndianRead for $int {
            fn from_le_slice(bytes: &[u8]) -> StdResult<Self, core::array::TryFromSliceError> {
                Ok(Self::from_le_bytes(bytes.try_into()?))
            }
        }
    )*
});

impl_EndianRead_for_ints!(u8, u16, u32, u64, usize, isize);

pub struct SliceReader<'a> {
    pos: usize,
    buf: &'a [u8],
}

impl<'a> SliceReader<'a> {
    pub fn new(buf: &'a [u8]) -> SliceReader<'a> {
        SliceReader { pos: 0, buf }
    }
}

impl<'a> AOTRead for SliceReader<'a> {
    fn pos(&self) -> usize {
        self.pos
    }
    fn is_empty(&mut self) -> Result<bool> {
        Ok(self.pos == self.buf.len())
    }
    fn read<T: EndianRead>(&mut self) -> Result<T> {
        let size = size_of::<T>();
        check!(
            self.pos + size <= self.buf.len(),
            InvalidFormatSnafu {
                pos: self.pos,
                msg: "unexpect EOF",
            }
        );
        let val = <T as EndianRead>::from_le_slice(&self.buf[self.pos..self.pos + size]).unwrap();
        self.pos += size;
        Ok(val)
    }
    fn skip(&mut self, count: usize) -> Result<()> {
        self.pos += count;
        Ok(())
    }
    fn read_exact(&mut self, len: usize) -> Result<Vec<u8>> {
        check!(
            self.pos + len <= self.buf.len(),
            InvalidFormatSnafu {
                pos: self.pos,
                msg: "unexpect EOF"
            }
        );
        let val = Vec::from(&self.buf[self.pos..self.pos + len]);
        self.pos += len;
        Ok(val)
    }
    fn read_to_mmap(&mut self, len: NonZeroUsize, extra: usize, code: bool) -> Result<MemMap> {
        let size = len.checked_add(extra).with_context(|| InvalidFormatSnafu {
            pos: self.pos,
            msg: "mmap overflow",
        })?;
        let mut mmap = MemMap::new(size, code)?;
        let len: usize = len.into();
        let src = &self.buf[self.pos..self.pos + len];
        (&mut mmap[..len]).copy_from_slice(src);
        self.pos += len;
        Ok(mmap)
    }
}

pub struct PAL<R> {
    reader: R,
    reloc: arch::Reloc,
}

impl<R: AOTRead> PAL<R> {
    pub fn new(reader: R) -> Self {
        PAL {
            reader,
            reloc: arch::Reloc::new(),
        }
    }
}

impl<R: AOTRead> PAL<R> {
    delegate::delegate! {
        to self.reader {
            pub fn pos(&self) -> usize;
            pub fn is_empty(&mut self) -> Result<bool>;
            pub fn read<T: EndianRead>(&mut self) -> Result<T>;
            pub fn read_string(&mut self) -> Result<String>;
            pub fn skip(&mut self, count: usize) -> Result<()>;
            pub fn read_exact(&mut self, len: usize) -> Result<Vec<u8>>;
            pub fn read_to_mmap(&mut self, len: NonZeroUsize, extra: usize, code: bool) -> Result<MemMap>;
        }
    }
    pub fn align<T>(&mut self) -> Result<()> {
        self.reader.align::<T>()
    }
    delegate::delegate! {
        to self.reloc {
            pub fn plt_table_size(&self) -> usize;
            pub fn get_native_symbol_index(&self, name: &str) -> Option<usize>;
            pub fn init_plt_table(&self, plt: &mut [u8]) -> Result<()>;
            pub fn apply_relocation(
                &mut self,
                code: &mut [u8],
                reloc: &AOTRelocation,
                addr: RelocTargetAddr,
                symbol: &str
            ) -> Result<()>;
        }
    }
}
