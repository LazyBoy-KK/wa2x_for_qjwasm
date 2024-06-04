// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::fmt::Display;

use crate::{
    instance::{InstanceInner, VMContext},
    VMFuncRef,
};

#[no_mangle]
pub unsafe extern "C" fn wa2x_memory_grow(vmctx: *mut VMContext, size: u32) -> u32 {
    InstanceInner::from_vmctx(vmctx, |inst| {
        let engine = inst.engine();
        let memory = inst.get_memory().unwrap();
        let val = match memory.grow(&engine, size) {
            Ok(old) => old,
            Err(_) => u32::MAX,
        };
        #[cfg(feature = "softmmu")]
        inst.grow_softmmu(val, val + size);
        val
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
    StackOverflow = 6,
    HeapMisaligned = 7,
    /// `div_s` instruction
    IntegerOverflow = 8,
    /// `div_s`, `div_u`, `rem_s`, `rem_u` instruction
    IntegerDivisionByZero = 9,
    BadConversionToInteger = 10,
}

impl Display for TrapEnum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TrapEnum::Unknown => f.write_str("unknown error"),
            TrapEnum::MemoryOutOfBounds => f.write_str("out of bounds memory access"),
            TrapEnum::TableOutOfBounds => {
                f.write_str("undefined element: out of bounds table access")
            }
            TrapEnum::IndirectCallToNull => f.write_str("call to null func ref"),
            TrapEnum::BadSignature => f.write_str("indirect call type mismatch"),
            TrapEnum::UnreachableCodeReached => f.write_str("unreachable"),
            TrapEnum::IntegerOverflow => f.write_str("integer overflow"),
            TrapEnum::IntegerDivisionByZero => f.write_str("integer divide by zero"),
            TrapEnum::BadConversionToInteger => f.write_str("invalid conversion to integer"),
            _ => panic!("unknown trap: {self:?}"),
        }
    }
}

impl From<TrapCode> for TrapEnum {
    fn from(value: TrapCode) -> Self {
        match value.0 {
            1 => TrapEnum::MemoryOutOfBounds,
            2 => TrapEnum::TableOutOfBounds,
            3 => TrapEnum::IndirectCallToNull,
            4 => TrapEnum::BadSignature,
            5 => TrapEnum::UnreachableCodeReached,
            8 => TrapEnum::IntegerOverflow,
            9 => TrapEnum::IntegerDivisionByZero,
            10 => TrapEnum::BadConversionToInteger,
            _ => TrapEnum::Unknown,
        }
    }
}

// TODO: need rewrite
// drop ~50% performance on zen4
#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_type_check(
    vmctx: *mut VMContext,
    type_index: u32,
    func: *const VMFuncRef,
) {
    let ref_type = func.as_ref().unwrap();
    let mismatch;
    if !ref_type.is_null() {
        mismatch = InstanceInner::from_vmctx(vmctx, |inst| {
            let real_type = &inst.module.metadata().func_types[type_index as usize];
            ref_type.ty() != real_type
        });
    } else {
        mismatch = true
    }
    if mismatch {
        crate::panic_any(TrapCode(TrapEnum::BadSignature as i32))
    }
}

#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_trap(_vmctx: *mut VMContext, reason: i32) -> ! {
    crate::panic_any(TrapCode(reason))
}
