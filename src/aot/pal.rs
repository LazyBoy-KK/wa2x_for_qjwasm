use super::*;
use core::fmt::Debug;
use core::ops::DerefMut;

#[cfg(any(unix, windows))]
pub use std_impl::*;

#[cfg(not(any(unix, windows)))]
pub use no_std_impl::*;

#[derive(Debug, Clone, Copy)]
pub enum RelocTargetAddr {
    AotSym(usize),
    NativeSym(usize),
}

pub trait AOTReloc {
    fn plt_table_size(&self) -> usize;
    fn native_symbol_table(&self) -> &'static phf::OrderedMap<&'static str, usize>;
    fn init_plt_table(&self, plt: &mut [u8]) -> Result<()>;
    fn apply_relocation(
        &self,
        code: &mut [u8],
        reloc: &AOTRelocation,
        addr: RelocTargetAddr,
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
    fn read_to_mmap(&mut self, len: usize) -> Result<MemMap>;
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

impl_EndianRead_for_ints!(u8, u16, u32, u64, usize);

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
    fn read_to_mmap(&mut self, len: usize) -> Result<MemMap> {
        let mut mmap = MemMap::new(len)?;
        let src = &self.buf[self.pos..self.pos + len];
        mmap.copy_from_slice(src);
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
            pub fn read_to_mmap(&mut self, len: usize) -> Result<MemMap>;
        }
    }
    pub fn align<T>(&mut self) -> Result<()> {
        self.reader.align::<T>()
    }
    delegate::delegate! {
        to self.reloc {
            pub fn plt_table_size(&self) -> usize;
            pub fn native_symbol_table(&self) -> &'static phf::OrderedMap<&'static str, usize>;
            pub fn init_plt_table(&self, plt: &mut [u8]) -> Result<()>;
            pub fn apply_relocation(
                &self,
                code: &mut [u8],
                reloc: &AOTRelocation,
                addr: RelocTargetAddr,
            ) -> Result<()>;
        }
    }
}

#[cfg(any(unix, windows))]
mod std_impl {
    use core::ops::Deref;
    use std::io::{BufReader, Read, Seek};

    use snafu::ResultExt;

    use super::*;

    pub struct StdReader<R> {
        pos: usize,
        size: usize,
        inner: BufReader<R>,
    }

    impl<R: Read + Seek> StdReader<R> {
        pub fn new(mut inner: R) -> Result<StdReader<R>> {
            let size = inner.seek(std::io::SeekFrom::End(0)).context(IOSnafu)? as usize;
            inner.seek(std::io::SeekFrom::Start(0)).context(IOSnafu)?;
            let inner = BufReader::new(inner);
            Ok(StdReader {
                pos: 0,
                size,
                inner,
            })
        }
    }

    impl<R: Read + Seek> AOTRead for StdReader<R> {
        fn pos(&self) -> usize {
            self.pos
        }
        fn is_empty(&mut self) -> Result<bool> {
            Ok(self.pos == self.size)
        }
        fn read<T: EndianRead>(&mut self) -> Result<T> {
            let size = size_of::<T>();
            check!(
                self.pos + size <= self.size,
                InvalidFormatSnafu {
                    pos: self.pos,
                    msg: "unexpect EOF",
                }
            );
            let mut tmp = [0u8; 8];
            self.inner.read_exact(&mut tmp[..size]).context(IOSnafu)?;
            let val = <T as EndianRead>::from_le_slice(&tmp[..size]).unwrap();
            self.pos += size;
            Ok(val)
        }
        fn skip(&mut self, count: usize) -> Result<()> {
            self.pos += count;
            self.inner
                .seek(std::io::SeekFrom::Current(count as i64))
                .context(IOSnafu)?;
            Ok(())
        }
        fn read_exact(&mut self, len: usize) -> Result<Vec<u8>> {
            check!(
                self.pos + len <= self.size,
                InvalidFormatSnafu {
                    pos: self.pos,
                    msg: "unexpect EOF"
                }
            );
            let mut buf = vec![0; len];
            self.inner.read_exact(&mut buf).context(IOSnafu)?;
            self.pos += len;
            Ok(buf)
        }
        fn read_to_mmap(&mut self, len: usize) -> Result<MemMap> {
            let mut mmap = MemMap::new(len)?;
            self.inner.read_exact(&mut mmap).context(IOSnafu)?;
            self.pos += len;
            Ok(mmap)
        }
    }

    #[derive(Debug, Default)]
    pub enum MemMap {
        Rw(memmap2::MmapMut),
        Ro(memmap2::Mmap),
        Rx(memmap2::Mmap),
        #[default]
        Uninit,
    }

    impl MemMap {
        pub fn new(size: usize) -> Result<Self> {
            Ok(MemMap::Rw(
                memmap2::MmapMut::map_anon(size).context(IOSnafu)?,
            ))
        }
        pub fn to_ro(self) -> Result<Self> {
            match self {
                MemMap::Rw(i) => Ok(MemMap::Ro(i.make_read_only().context(IOSnafu)?)),
                MemMap::Rx(i) => {
                    let mmapmut = i.make_mut().context(IOSnafu)?;
                    Ok(MemMap::Ro(mmapmut.make_read_only().context(IOSnafu)?))
                }
                MemMap::Ro(_) => Ok(self),
                MemMap::Uninit => Err(Error::IOError {
                    source: std::io::Error::new(std::io::ErrorKind::NotFound, "uninitialized mmap"),
                }),
            }
        }
        pub fn to_rw(self) -> Result<Self> {
            match self {
                MemMap::Ro(i) | MemMap::Rx(i) => Ok(MemMap::Rw(i.make_mut().context(IOSnafu)?)),
                MemMap::Rw(_) => Ok(self),
                MemMap::Uninit => Err(Error::IOError {
                    source: std::io::Error::new(std::io::ErrorKind::NotFound, "uninitialized mmap"),
                }),
            }
        }
        pub fn to_rx(self) -> Result<Self> {
            match self {
                MemMap::Rw(i) => Ok(MemMap::Ro(i.make_exec().context(IOSnafu)?)),
                MemMap::Ro(i) => {
                    let mmapmut = i.make_mut().context(IOSnafu)?;
                    Ok(MemMap::Ro(mmapmut.make_exec().context(IOSnafu)?))
                }
                MemMap::Rx(_) => Ok(self),
                MemMap::Uninit => Err(Error::IOError {
                    source: std::io::Error::new(std::io::ErrorKind::NotFound, "uninitialized mmap"),
                }),
            }
        }
    }

    impl Deref for MemMap {
        type Target = [u8];
        fn deref(&self) -> &Self::Target {
            match self {
                Self::Ro(i) | Self::Rx(i) => &i,
                Self::Rw(i) => &i,
                Self::Uninit => &[],
            }
        }
    }

    impl DerefMut for MemMap {
        fn deref_mut(&mut self) -> &mut Self::Target {
            match self {
                Self::Rw(i) => i,
                _ => panic!("Try to write read only mmap"),
            }
        }
    }
}

mod no_std_impl {
    use core::ops::Deref;

    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum MemState {
        Ro,
        Rw,
        Rx,
    }
    pub struct MemMap {
        inner: Vec<u8>,
        state: MemState,
    }

    impl MemMap {
        pub fn new(size: usize) -> Result<Self> {
            Ok(MemMap {
                inner: vec![0; size],
                state: MemState::Rw,
            })
        }
        pub fn to_ro(mut self) -> Result<Self> {
            self.state = MemState::Ro;
            Ok(self)
        }
        pub fn to_rw(mut self) -> Result<Self> {
            self.state = MemState::Rw;
            Ok(self)
        }
        pub fn to_rx(mut self) -> Result<Self> {
            self.state = MemState::Rx;
            Ok(self)
        }
    }

    impl Deref for MemMap {
        type Target = [u8];
        fn deref(&self) -> &Self::Target {
            self.inner.deref()
        }
    }

    impl DerefMut for MemMap {
        fn deref_mut(&mut self) -> &mut Self::Target {
            if self.state == MemState::Rw {
                self.inner.deref_mut()
            } else {
                panic!("Try to write read only mmap")
            }
        }
    }
}
