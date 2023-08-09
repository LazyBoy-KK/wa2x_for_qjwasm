use std::{path::PathBuf, sync::Arc};

use color_eyre::Result;

mod memory;

pub(crate) use memory::PAGE_SIZE;

#[derive(Debug, Default)]
pub struct Config {
    #[cfg(any(feature = "jit", feature = "external_aot"))]
    pub(crate) enable_cache: bool,
    #[cfg(feature = "external_aot")]
    pub(crate) enable_external_aot: bool,
    #[cfg(feature = "jit")]
    pub(crate) enable_jit: bool,
    #[cfg(any(feature = "jit", feature = "external_aot"))]
    pub(crate) cache: PathBuf,
    #[cfg(feature = "external_aot")]
    pub aot_compiler: PathBuf,
}

#[derive(Clone)]
pub struct Engine {
    inner: Arc<EngineInner>,
}

struct EngineInner {
    config: Config,
}

impl Engine {
    pub fn new(config: Config) -> Result<Engine> {
        // init signal handler
        // init compiler
        let inner = Arc::new(EngineInner { config });
        Ok(Engine { inner })
    }
    pub fn config(&self) -> &Config {
        &self.inner.config
    }
    pub fn table_size_limit(&self) -> u32 {
        u16::MAX as u32
    }
}
