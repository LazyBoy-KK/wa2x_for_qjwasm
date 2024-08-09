// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{borrow::Cow, boxed::Box, sync::Arc, vec::Vec};
use core::marker::PhantomData;

use hashbrown::{hash_map::Entry, HashMap};

use crate::{
    module::ValRaw, AsContext, AsContextMut, Caller, Engine, Error, Extern, Func, FuncType,
    ImportType, Instance, Module, Result, Val,
};

use super::IntoFunc;

// vendor from wasmtime 12.0
// commit de4ede08265e8e984a8fd34be5c0986e13b646b0
#[derive(Clone)]
pub struct Linker<T> {
    engine: Engine,
    string2idx: HashMap<Arc<str>, u32>,
    strings: Vec<Arc<str>>,
    map: HashMap<ImportKey, Extern>,
    allow_shadowing: bool,
    allow_unknown_exports: bool,
    _maker: PhantomData<fn() -> T>,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
struct ImportKey {
    name: u32,
    module: u32,
}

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

    // TODO: unknown import
    // use array call trampline
    pub fn define_unknown_imports_as_traps(&mut self, module: &Module) -> Result<()> {
        todo!()
    }

    // TODO: unknown import
    // use array call trampline
    pub fn define_unknown_imports_as_default_values(&mut self, module: &Module) -> Result<()> {
        todo!()
    }

    pub fn define(
        &mut self,
        module: &str,
        name: &str,
        item: impl Into<Extern>,
    ) -> Result<&mut Self> {
        let key = self.import_key(module, Some(name));
        self.insert(key, item.into())?;
        Ok(self)
    }

    fn insert(&mut self, key: ImportKey, item: Extern) -> Result<()> {
        match self.map.entry(key) {
            Entry::Occupied(_) if !self.allow_shadowing => {
                return Error::type_mismatch();
            }
            Entry::Occupied(mut o) => {
                o.insert(item);
            }
            Entry::Vacant(v) => {
                v.insert(item);
            }
        }
        Ok(())
    }

    fn import_key(&mut self, module: &str, name: Option<&str>) -> ImportKey {
        ImportKey {
            module: self.intern_str(module),
            name: name
                .map(|name| self.intern_str(name))
                .unwrap_or(u32::max_value()),
        }
    }

    fn intern_str(&mut self, string: &str) -> u32 {
        if let Some(idx) = self.string2idx.get(string) {
            return *idx;
        }
        let string: Arc<str> = string.into();
        let idx = self.strings.len().try_into().unwrap();
        self.strings.push(string.clone());
        self.string2idx.insert(string, idx);
        idx
    }

    // TODO: remove store usage: HostFunc
    pub fn func_new(
        &mut self,
        store: impl AsContextMut<Data = T>,
        module: &str,
        name: &str,
        ty: FuncType,
        func: impl Fn(Caller<'_, T>, &[Val], &mut [Val]) -> Result<()> + Send + Sync + 'static,
    ) -> Result<&mut Self> {
        let func = Func::new(store, ty, func);
        self.define(module, name, func)
    }

    // TODO: remove store usage: HostFunc
    pub unsafe fn func_new_unchecked(
        &mut self,
        store: impl AsContextMut<Data = T>,
        module: &str,
        name: &str,
        ty: FuncType,
        func: impl Fn(Caller<'_, T>, &mut [ValRaw]) -> Result<()> + Send + Sync + 'static,
    ) -> Result<&mut Self> {
        let func = Func::new_unchecked(store, ty, func);
        self.define(module, name, func)
    }

    // TODO: remove store usage: HostFunc
    pub fn func_wrap<Params, Args>(
        &mut self,
        store: impl AsContextMut<Data = T>,
        module: &str,
        name: &str,
        func: impl IntoFunc<T, Params, Args>,
    ) -> Result<&mut Self> {
        let func = Func::wrap(store, func);
        self.define(module, name, func)
    }

    pub fn instance(
        &mut self,
        mut store: impl AsContextMut<Data = T>,
        module_name: &str,
        instance: Instance,
    ) -> Result<&mut Self> {
        let mut store = store.as_context_mut();
        let exports = instance
            .exports(&mut store)
            .map(|e| {
                (
                    self.import_key(module_name, Some(e.name())),
                    e.into_extern(),
                )
            })
            .collect::<Vec<_>>();
        for (key, export) in exports {
            self.insert(key, export)?;
        }
        Ok(self)
    }

    pub fn alias(
        &mut self,
        module: &str,
        name: &str,
        as_module: &str,
        as_name: &str,
    ) -> Result<&mut Self> {
        let src = self.import_key(module, Some(name));
        let dst = self.import_key(as_module, Some(as_name));
        match self.map.get(&src).cloned() {
            Some(item) => self.insert(dst, item)?,
            None => return Error::type_mismatch(),
        }
        Ok(self)
    }

    pub fn alias_module(&mut self, module: &str, as_module: &str) -> Result<()> {
        let module = self.intern_str(module);
        let as_module = self.intern_str(as_module);
        let items = self
            .map
            .iter()
            .filter(|(key, _def)| key.module == module)
            .map(|(key, def)| (key.name, def.clone()))
            .collect::<Vec<_>>();
        for (name, item) in items {
            self.insert(
                ImportKey {
                    module: as_module,
                    name,
                },
                item,
            )?;
        }
        Ok(())
    }

    pub fn instantiate(
        &self,
        store: impl AsContextMut<Data = T>,
        module: &Module,
    ) -> Result<Instance> {
        let mut imports = Vec::with_capacity(module.imports().len());
        for import in module.imports() {
            let import = self
                .get_by_import(&import)
                .ok_or_else(|| Box::new(Error::UnResolvedImport))?;
            imports.push(import)
        }
        Instance::new(store, module, &imports)
    }

    pub fn iter<'a: 'p, 'p>(
        &'a self,
        mut store: impl AsContextMut<Data = T> + 'p,
    ) -> impl Iterator<Item = (&str, &str, Extern)> + 'p {
        self.map.iter().map(move |(key, item)| {
            let store = store.as_context_mut();
            (
                &*self.strings[key.module as usize],
                &*self.strings[key.name as usize],
                item.clone(),
            )
        })
    }

    pub fn get(&self, module: &str, name: &str) -> Option<Extern> {
        self._get(module, name).cloned()
    }

    pub fn get_by_import(&self, import: &ImportType<'_>) -> Option<Extern> {
        self._get(import.module(), import.name()).cloned()
    }

    fn _get(&self, module: &str, name: &str) -> Option<&Extern> {
        let key = ImportKey {
            module: *self.string2idx.get(module)?,
            name: *self.string2idx.get(name)?,
        };
        self.map.get(&key)
    }
}
