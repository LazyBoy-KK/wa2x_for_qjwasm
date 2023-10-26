// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::panic::UnwindSafe;

use crate::{Error, Result};

#[cfg(feature = "std")]
pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(f: F) -> Result<R> {
    match std::panic::catch_unwind(f) {
        Ok(r) => Ok(r),
        Err(e) => match e.downcast::<Box<Error>>() {
            Ok(e) => Err(*e),
            Err(e) => Err(Box::new(Error::Unknown)),
        },
    }
}

#[cfg(not(feature = "std"))]
pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(f: F) -> Result<R> {
    // FIXME: using unwinding or sjlj
    Ok(f())
}
