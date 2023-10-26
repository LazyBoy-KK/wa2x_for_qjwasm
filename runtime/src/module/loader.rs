// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use crate::module::Module;

impl Module {
    // accept aot file only
    #[cfg(feature = "elf_loader")]
    pub unsafe fn from_aot(engine: &Engine, bytes: impl AsRef<[u8]>) -> Result<Module> {
        todo!() // FIXME:
    }
}
