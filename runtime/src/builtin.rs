// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::{
    ffi::c_void,
    fmt::Display,
    sync::atomic::{AtomicU32, AtomicU64, Ordering},
    time::Duration,
};

use crate::{
    instance::{InstanceInner, VMContext},
    VMFuncRef, ValRaw,
};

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
    /// unaligned atomic
    HeapMisaligned = 7,
    /// `div_s` instruction
    IntegerOverflow = 8,
    /// `div_s`, `div_u`, `rem_s`, `rem_u` instruction
    IntegerDivisionByZero = 9,
    /// `trunc_s`, `trunc_u` instruction
    BadConversionToInteger = 10,
    /// atomic wait on non-shared memory
    AtomicWaitNonSharedMemory = 11,
}

impl Display for TrapEnum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TrapEnum::Unknown => f.write_str("unknown error"),
            TrapEnum::MemoryOutOfBounds => f.write_str("out of bounds memory access"),
            TrapEnum::TableOutOfBounds => {
                f.write_str("undefined element: out of bounds table access")
            }
            TrapEnum::IndirectCallToNull => f.write_str("uninitialized element"),
            TrapEnum::BadSignature => f.write_str("indirect call type mismatch"),
            TrapEnum::UnreachableCodeReached => f.write_str("unreachable"),
            TrapEnum::StackOverflow => f.write_str("call stack exhausted"),
            TrapEnum::HeapMisaligned => f.write_str("unaligned atomic"),
            TrapEnum::IntegerOverflow => f.write_str("integer overflow"),
            TrapEnum::IntegerDivisionByZero => f.write_str("integer divide by zero"),
            TrapEnum::BadConversionToInteger => f.write_str("invalid conversion to integer"),
            TrapEnum::AtomicWaitNonSharedMemory => {
                f.write_str("atomic wait on non-shared memory, expected shared memory")
            }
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
            6 => TrapEnum::StackOverflow,
            7 => TrapEnum::HeapMisaligned,
            8 => TrapEnum::IntegerOverflow,
            9 => TrapEnum::IntegerDivisionByZero,
            10 => TrapEnum::BadConversionToInteger,
            11 => TrapEnum::AtomicWaitNonSharedMemory,
            _ => TrapEnum::Unknown,
        }
    }
}

#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_trap(_vmctx: *mut VMContext, reason: i32) -> ! {
    crate::panic_any(TrapCode(reason))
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
    if ref_type.type_index == u32::MAX {
        crate::panic_any(TrapCode(TrapEnum::IndirectCallToNull as i32))
    }
    let mismatch = if !ref_type.is_null() {
        InstanceInner::from_vmctx(vmctx, |inst| {
            let real_type = &inst.module.metadata().func_types[type_index as usize];
            ref_type.ty() != real_type
        })
    } else {
        true
    };
    if mismatch {
        crate::panic_any(TrapCode(TrapEnum::BadSignature as i32))
    }
}

#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_memory_init(
    vmctx: *mut VMContext,
    data_index: u32,
    len: u32,
    src_offset: u32,
    dst_offset: u32,
) {
    let err = InstanceInner::from_vmctx(vmctx, |inst| {
        inst.init_memory(data_index, len, src_offset, dst_offset)
    });
    if let Err(e) = err {
        crate::panic_any(e)
    }
}

// do nothing
#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_data_drop(vmctx: *mut VMContext, data_index: u32) {}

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

#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_table_init(
    vmctx: *mut VMContext,
    elem_index: u32,
    table: u32,
    len: u32,
    src_offset: u32,
    dst_offset: u32,
) {
    let err = InstanceInner::from_vmctx(vmctx, |inst| {
        inst.init_table(elem_index, table, len, src_offset, dst_offset)
    });
    if let Err(e) = err {
        crate::panic_any(e)
    }
}

// do nothing
#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_elem_drop(vmctx: *mut VMContext, elem_index: u32) {}

#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_table_grow(
    vmctx: *mut VMContext,
    table: u32,
    size: u32,
    init: usize,
) -> u32 {
    let res = InstanceInner::from_vmctx(vmctx, |inst| {
        let table = inst.offsets().tables[table as usize].clone();
        let mut table_inst = inst.get_table(&table);
        let init = ValRaw::i64(init as i64);
        let init = init
            .get_val(wasmparser::ValType::Ref(table.ty))
            .into_ref()
            .unwrap();
        let res = table_inst.grow(size, init);
        // FIXME: use stable address in indirect table
        let ptr_ptr: *mut *mut usize = inst.vmctx_plus_offset_mut(table.index);
        let len_ptr: *mut *mut u32 = inst.vmctx_plus_offset_mut(table.len_ptr);
        let (ptr, len) = match table_inst.raw {
            crate::VMRawTableInstance::ExternRefIndirect(t) => (t.ptr.cast(), t.len_cap.cast()),
            crate::VMRawTableInstance::FuncRefIndirect(t) => (t.ptr.cast(), t.len_cap.cast()),
            _ => unreachable!(),
        };
        ptr_ptr.write(ptr);
        len_ptr.write(len);
        res
    });
    match res {
        Ok(res) => res,
        Err(e) => {
            if matches!(e.as_ref(), crate::Error::TableOverflow) {
                u32::MAX
            } else {
                crate::panic_any(e)
            }
        }
    }
}

#[cfg(feature = "threads")]
#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_atomic_notify(
    vmctx: *mut VMContext,
    addr: *mut u32,
    count: u32,
) -> u32 {
    InstanceInner::from_vmctx(vmctx, |inst| match inst.get_shared_memory_inner() {
        Some(mem) => mem.atomic_notify(AtomicU32::from_ptr(addr), count),
        None => 0,
    })
}

#[cfg(feature = "threads")]
#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_atomic_wait32(
    vmctx: *mut VMContext,
    addr: *mut u32,
    expected: u32,
    timeout: i64,
) -> u32 {
    let timeout = if timeout < 0 {
        None
    } else {
        Some(Duration::from_nanos(timeout as u64))
    };
    let res = InstanceInner::from_vmctx(vmctx, |inst| match inst.get_shared_memory_inner() {
        Some(mem) => Ok(mem.atomic_wait32(AtomicU32::from_ptr(addr), expected, timeout)),
        None => Err(TrapEnum::AtomicWaitNonSharedMemory),
    });
    match res {
        Ok(res) => res as u32,
        Err(e) => crate::panic_any(TrapCode(e as i32)),
    }
}

#[cfg(feature = "threads")]
#[no_mangle]
pub unsafe extern "C-unwind" fn wa2x_atomic_wait64(
    vmctx: *mut VMContext,
    addr: *mut u64,
    expected: u64,
    timeout: i64,
) -> u32 {
    let timeout = if timeout < 0 {
        None
    } else {
        Some(Duration::from_nanos(timeout as u64))
    };
    let res = InstanceInner::from_vmctx(vmctx, |inst| match inst.get_shared_memory_inner() {
        Some(mem) => Ok(mem.atomic_wait64(AtomicU64::from_ptr(addr), expected, timeout)),
        None => Err(TrapEnum::AtomicWaitNonSharedMemory),
    });
    match res {
        Ok(res) => res as u32,
        Err(e) => crate::panic_any(TrapCode(e as i32)),
    }
}
