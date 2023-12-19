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

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct TrapCode(pub i32);

#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum TrapEnum {
    Unknown = 0,
    MemoryOutOfBounds = 1,
    /// `call_indirect` instruction failed
    TableOutOfBounds = 2,
    /// `call_indirect` instruction failed
    IndirectCallToNull = 3,
    /// `call_indirect` instruction failed
    BadSignature = 4,
    /// `unreachable` instruction
    UnreachableCodeReached = 5,
}

impl From<TrapCode> for TrapEnum {
    fn from(value: TrapCode) -> Self {
        match value.0 {
            1 => TrapEnum::MemoryOutOfBounds,
            2 => TrapEnum::TableOutOfBounds,
            3 => TrapEnum::IndirectCallToNull,
            4 => TrapEnum::BadSignature,
            5 => TrapEnum::UnreachableCodeReached,
            _ => TrapEnum::Unknown,
        }
    }
}

#[no_mangle]
unsafe extern "C-unwind" fn wa2x_trap(_vmctx: *mut VMContext, reason: i32) -> ! {
    crate::panic_any(TrapCode(reason))
}
