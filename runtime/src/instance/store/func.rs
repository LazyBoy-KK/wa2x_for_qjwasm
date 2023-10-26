// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::{ffi::c_void, marker::PhantomData};

use super::*;
use crate::{AsContext, AsContextMut, FuncType, Result, Val, VMFuncRef};

pub(crate) struct StoreFunc {
    ptr: *const VMFuncRef,
    ty: &'static FuncType,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Func(Stored<StoreFunc>);

impl Func {
    pub fn new<T>(
        store: impl AsContextMut<Data = T>,
        ty: FuncType,
        func: impl Fn(&[Val], &mut [Val]) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        todo!()
    }

    pub fn wrap<T, Params, Results>(
        store: impl AsContextMut<Data = T>,
        func: impl IntoFunc<T, Params, Results>,
    ) -> Self {
        todo!()
    }

    pub fn ty(&self, store: impl AsContext) -> FuncType {
        todo!()
    }

    pub fn call(
        &self,
        store: impl AsContextMut,
        params: &[Val],
        results: &mut [Val],
    ) -> Result<()> {
        todo!()
    }

    pub fn typed<Params: WasmParams, Results: WasmResults>(
        &self,
        store: impl AsContext,
    ) -> Result<TypedFunc<Params, Results>> {
        todo!()
    }
}

pub struct TypedFunc<Params, Results> {
    _maker: PhantomData<fn(Params) -> Results>,
    inner: Func,
}

pub unsafe trait IntoFunc<T, Params, Results>: Send {}

pub unsafe trait WasmTy: Send {
    type Abi: Copy;
}

macro_rules! primitive {
    ($($ident: ident => $abi: ident;)*) => {$(
        unsafe impl WasmTy for $ident {
            type Abi = $ident;
        }
    )*}
}

primitive! {
    i32 => i32;
    u32 => i32;
    i64 => i64;
    u64 => i64;
    f32 => f32;
    f64 => f64;
}

pub unsafe trait WasmParams: Send {}

pub unsafe trait WasmResults: WasmParams {}
