// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use crate::instance::{InstanceInner, VMContext};

#[no_mangle]
unsafe extern "C" fn wa2x_memory_grow(vmctx: *mut VMContext, size: u32) -> u32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let engine = inst.engine();
        let memory = inst.get_memory().unwrap();
        match memory.grow(&engine, size) {
            Ok(old) => old,
            Err(_) => u32::MAX,
        }
    })
}

#[no_mangle]
unsafe extern "C-unwind" fn wa2x_trap(_vmctx: *mut VMContext, reason: u32) -> ! {
    panic!("trap with code {}", reason);
}
