// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{string::String, sync::Arc, vec::Vec};
use core::num::NonZeroU32;
#[cfg(feature = "std")]
use std::path::PathBuf;

use crate::{module::ImportFuncLinkage, Result};
mod memory;
#[cfg(target_pointer_width = "64")]
pub(crate) use memory::MAX_MEM;
pub(crate) use memory::PAGE_SIZE;
pub use memory::*;

#[derive(Debug, educe::Educe)]
#[educe(Default)]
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
    #[cfg(feature = "external_aot")]
    pub aot_compiler_args: Vec<String>,
    #[cfg(any(feature = "jit", feature = "external_aot"))]
    pub force_linkage: Option<ImportFuncLinkage>,
    #[educe(Default(expression = 1024 * 128))]
    pub stack_size: u32,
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
        crate::unwind::init();
        let inner = Arc::new(EngineInner { config });
        Ok(Engine { inner })
    }

    pub fn config(&self) -> &Config {
        &self.inner.config
    }

    pub const fn table_size_limit(&self) -> NonZeroU32 {
        NonZeroU32::new(u16::MAX as u32).unwrap()
    }
}
