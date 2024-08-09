// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::{
    any::Any,
    ffi::c_void,
    marker::PhantomData,
    ptr::{null_mut, NonNull},
};

use super::*;
use crate::{
    instance::inner::{VMArrayCall, VMArrayCallContext},
    module::{ValRaw, ValRawSize, V128},
    AsContext, AsContextMut, Error, FuncType, Result, SendSyncPtr, VMContext, VMFuncRef, Val,
    ValType,
};

pub enum StoredFuncRef {
    HostArrayCall {
        array_call: Box<dyn Fn(*mut VMContext, *mut ValRaw) -> Result<()>>,
        trampoline: unsafe extern "C-unwind" fn(*mut VMArrayCallContext, *mut ValRaw),
        ty: FuncType,
    },
    HostNativeCall {
        native_call: SendSyncPtr<c_void>,
        ty: FuncType,
    },
    Wasm(VMFuncRef),
}

impl StoredFuncRef {
    fn ty(&self) -> FuncType {
        match self {
            Self::HostArrayCall { ty, .. } => ty.clone(),
            Self::HostNativeCall { ty, .. } => ty.clone(),
            Self::Wasm(func) => unsafe { func.ty().clone() },
        }
    }
    pub(crate) fn drop_manually(&mut self) {
        match self {
            Self::Wasm(func) => func.drop_manually(),
            _ => {}
        }
    }
}

impl VMFuncRef {
    /// This is used in Table.{new, set, grow, fill}
    /// Please note this function only accept function from wasm (StoredFuncRef::Wasm) (exported or from Table.get)
    /// Host function must be imported into a instance, and can't set into a table value via this function
    /// See: https://github.com/WebAssembly/design/issues/1408
    pub(crate) fn from_func(store: &mut StoreArena, func: Func) -> Result<Self> {
        let func = &store[func.0];
        match func {
            StoredFuncRef::Wasm(f) => Ok(f.clone()),
            _ => Error::type_mismatch(),
        }
    }
}

impl StoreArena {
    // TODO: for Func.call on Func from Func.new
    fn get_default_instance(&mut self) -> *mut VMContext {
        todo!("create a empty module and empty instance")
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Func(pub(crate) Stored<StoredFuncRef>);

impl Func {
    // TODO: redisign
    pub fn new<T>(
        store: impl AsContextMut<Data = T>,
        ty: FuncType,
        func: impl Fn(Caller<'_, T>, &[Val], &mut [Val]) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        unsafe {
            let ty1 = ty.clone();
            let params_len = ty.params().iter().map(|t| t.size()).sum();
            let results_len = ty.results().iter().map(|t| t.size()).sum();
            Func::new_unchecked(store, ty1, move |mut caller, values| {
                let mut buf = Vec::with_capacity(params_len + results_len);
                let mut valraws = values.iter();
                for ty in ty.params().into_iter() {
                    match ty {
                        ValType::V128 => {
                            let low = valraws.next().unwrap().v128half;
                            let high = valraws.next().unwrap().v128half;
                            buf.push(Val::V128(V128::new(low, high)));
                        }
                        ValType::Ref(_) => todo!("ref"),
                        _ => {
                            buf.push(valraws.next().unwrap().get_val(*ty));
                        }
                    }
                }
                buf.extend(core::iter::repeat(Val::I32(0)).take(results_len));
                let (params, results) = buf.split_at_mut(params_len);
                func(caller.sub_caller(), params, results)?;
                let mut results = results.iter();
                let mut valraws = values.iter_mut();
                for ty in ty.results().into_iter() {
                    let res = results.next().unwrap();
                    if res.ty() != *ty {
                        return Error::type_mismatch();
                    }
                    match ty {
                        ValType::V128 => {
                            let [low, high] = res.v128_into_raw();
                            *valraws.next().unwrap() = low;
                            *valraws.next().unwrap() = high;
                        }
                        ValType::Ref(_) => todo!("ref"),
                        _ => {
                            *valraws.next().unwrap() = res.into_raw();
                        }
                    }
                }
                Ok(())
            })
        }
    }

    // TODO: redisign
    pub unsafe fn new_unchecked<T>(
        mut store: impl AsContextMut<Data = T>,
        ty: FuncType,
        func: impl Fn(Caller<'_, T>, &mut [ValRaw]) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        type ArrayCall = dyn Fn(*mut VMContext, *mut ValRaw) -> Result<()>;
        let len = ty.params().len().max(ty.results().len());
        let func = move |caller_vmctx, values: *mut ValRaw| {
            let values = core::slice::from_raw_parts_mut(values, len);
            Caller::<T>::with(caller_vmctx, |mut caller| func(caller.sub_caller(), values))
        };
        let array_call: Box<ArrayCall> = Box::new(func);

        unsafe extern "C-unwind" fn array_call_trampoline<T>(
            func: *mut VMArrayCallContext,
            params: *mut ValRaw,
        ) {
            let func = VMArrayCall::from_vmctx(func).as_ref().unwrap();
            let array_call = core::mem::transmute::<_, &ArrayCall>(func.array_call);
            let vmctx = func.ctx.vmctx;
            if let Err(e) = array_call(vmctx, params) {
                crate::panic_any(e)
            }
        }

        let func = StoredFuncRef::HostArrayCall {
            array_call,
            trampoline: array_call_trampoline::<T>,
            ty,
        };
        Self::from_raw(&mut store.as_context_mut().0.arena, func)
    }

    pub fn from_native_call(
        mut store: impl AsContextMut,
        native_call: NonNull<c_void>,
        ty: FuncType,
    ) -> Func {
        let native_call = SendSyncPtr::new(native_call);
        let func = StoredFuncRef::HostNativeCall { native_call, ty };
        Self::from_raw(&mut store.as_context_mut().0.arena, func)
    }

    #[inline]
    pub(crate) fn from_raw(store: &mut StoreArena, func: StoredFuncRef) -> Func {
        Self(store.insert(func))
    }

    // TODO: typed func
    pub fn wrap<T, Params, Results>(
        store: impl AsContextMut<Data = T>,
        func: impl IntoFunc<T, Params, Results>,
    ) -> Self {
        todo!()
    }

    pub fn ty(&self, store: impl AsContext) -> FuncType {
        let store = store.as_context();
        store[self.0].ty()
    }

    // TODO: typed func/arrray call func
    pub fn call<T>(
        &self,
        mut store: impl AsContextMut<Data = T>,
        params: &[Val],
        results: &mut [Val],
    ) -> Result<()> {
        let store = store.as_context_mut();
        let ty = self.ty(&store);
        if params.len() != ty.params().len() || results.len() != ty.results().len() {
            return Err(Box::new(Error::TypeMismatch));
        }
        for (val, t) in params.into_iter().zip(ty.params()) {
            if val.ty() != *t {
                return Err(Box::new(Error::TypeMismatch));
            }
        }
        match &store[self.0] {
            StoredFuncRef::Wasm(f) => unsafe { f.call_unchecked(&ty, params, results)? },
            StoredFuncRef::HostArrayCall {
                array_call,
                trampoline,
                ty,
            } => {
                todo!();
                // if let Some(func) = array_call
                //     .downcast_ref::<Box<dyn Fn(Caller<'_, T>, &[Val], &mut [Val]) -> Result<()>>>()
                // {
                //     let caller = store.0.arena.get_default_instance();
                //     unsafe {
                //         Caller::with(caller, |caller| func(caller, params, results))?;
                //     }
                // }
                // Ok(())
            }
            _ => todo!("typed func"),
        }
        Ok(())
    }

    // TODO: typed func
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
