use core::num::NonZeroUsize;
use std::io::{BufReader, Read, Seek};

use snafu::ResultExt;

use crate::aot::*;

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
    fn read_to_mmap(&mut self, len: NonZeroUsize, extra: usize, code: bool) -> Result<MemMap> {
        let size = len.checked_add(extra).with_context(|| InvalidFormatSnafu {
            pos: self.pos,
            msg: "mmap overflow",
        })?;
        let mut mmap = MemMap::new(size, code)?;
        let len: usize = len.into();
        self.inner.read_exact(&mut mmap[..len]).context(IOSnafu)?;
        self.pos += len;
        Ok(mmap)
    }
}
