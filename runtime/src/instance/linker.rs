// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{borrow::Cow, sync::Arc, vec::Vec};
use core::marker::PhantomData;

use hashbrown::HashMap;

use crate::{
    AsContext, AsContextMut, Engine, Extern, Func, FuncType, ImportType, Instance, Module, Result,
};
#[derive(Clone)]
pub struct Linker<T> {
    engine: Engine,
    string2idx: HashMap<Cow<'static, Arc<str>>, u32>,
    strings: Vec<Cow<'static, Arc<str>>>,
    map: HashMap<ImportKey, Definition>,
    allow_shadowing: bool,
    allow_unknown_exports: bool,
    _maker: PhantomData<fn() -> T>,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
struct ImportKey {
    name: u32,
    module: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Definition {}

impl<T> Linker<T> {
    pub fn new(engine: &Engine) -> Linker<T> {
        Linker {
            engine: engine.clone(),
            string2idx: HashMap::new(),
            strings: Vec::new(),
            map: HashMap::new(),
            allow_shadowing: false,
            allow_unknown_exports: false,
            _maker: PhantomData,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn allow_shadowing(&mut self, allow: bool) -> &mut Self {
        self.allow_shadowing = allow;
        self
    }

    pub fn allow_unknown_exports(&mut self, allow: bool) -> &mut Self {
        self.allow_unknown_exports = allow;
        self
    }

    #[cfg(feature = "ffi")]
    pub fn define_unknown_imports_as_traps(&mut self, module: &Module) -> Result<()> {
        todo!()
    }

    #[cfg(feature = "ffi")]
    pub fn define_unknown_imports_as_default_values(&mut self, module: &Module) -> Result<()> {
        todo!()
    }

    pub fn define(
        &mut self,
        store: impl AsContext<Data = T>,
        module: &str,
        name: &str,
        item: impl Into<Extern>,
    ) -> Result<&mut Self> {
        todo!()
    }

    pub fn func_new(
        &mut self,
        module: &str,
        name: &str,
        ty: FuncType,
        func: (),
    ) -> Result<&mut Self> {
        Ok(self)
    }

    pub unsafe fn func_new_unchecked(
        &mut self,
        module: &str,
        name: &str,
        ty: FuncType,
        func: (),
    ) -> Result<&mut Self> {
        Ok(self)
    }

    pub fn func_wrap<Params, Args>(
        &mut self,
        module: &str,
        name: &str,
        func: (),
    ) -> Result<&mut Self> {
        Ok(self)
    }

    pub fn instance(
        &mut self,
        store: impl AsContextMut<Data = T>,
        module_name: &str,
        instance: Instance,
    ) -> Result<&mut Self> {
        Ok(self)
    }

    pub fn module(
        &mut self,
        store: impl AsContextMut<Data = T>,
        module_name: &str,
        module: &Module,
    ) -> Result<&mut Self> {
        Ok(self)
    }

    pub fn alias(
        &mut self,
        module: &str,
        name: &str,
        as_module: &str,
        as_name: &str,
    ) -> Result<&mut Self> {
        Ok(self)
    }

    pub fn alias_module(&mut self, module: &str, as_module: &str) -> Result<()> {
        Ok(())
    }

    pub fn instantiate(
        &self,
        store: impl AsContextMut<Data = T>,
        module: &Module,
    ) -> Result<Instance> {
        todo!()
    }

    // pub fn iter<'a: 'p, 'p>(
    //     &'a self,
    //     store: impl AsContextMut<Data = T> + 'p
    // ) -> impl Iterator<Item = (&str, &str, Extern)> + 'p { todo!()
    // }

    pub fn get(
        &self,
        store: impl AsContextMut<Data = T>,
        module: &str,
        name: &str,
    ) -> Option<Extern> {
        todo!()
    }

    pub fn get_by_import(
        &self,
        store: impl AsContextMut<Data = T>,
        import: &ImportType<'_>,
    ) -> Option<Extern> {
        todo!()
    }

    pub fn get_default(&self, store: impl AsContextMut<Data = T>, module: &str) -> Result<Func> {
        todo!()
    }
}
