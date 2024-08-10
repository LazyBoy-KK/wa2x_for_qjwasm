// Copyright (C) 2023 韩朴宇.
// Copyright (C) 2018-2023 The Wasmtime Project Developers.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use alloc::{boxed::Box, vec::Vec};
use core::{
    fmt::Debug,
    marker::PhantomData,
    mem::{forget, ManuallyDrop},
    num::{NonZeroU32, NonZeroU64},
    ops::{Index, IndexMut},
    sync::atomic::AtomicU32,
};

use crate::{InstanceInner, Result, VMFuncRef};

mod context;
mod externs;
mod func;
mod linker;
mod types;

pub use context::*;
pub use externs::*;
pub use func::*;
pub use linker::*;
pub use types::*;

use super::{VMGlobalInstance, VMMemoryInstance};
use crate::{Engine, GlobalType, MemoryType, VMTableInstance, Val};

pub struct Store<T> {
    inner: ManuallyDrop<Box<StoreInner<T>>>,
}

impl<T> Store<T> {
    pub fn new(engine: &Engine, data: T) -> Self {
        let inner = Box::new(StoreInner {
            arena: StoreArena::new(),
            engine: engine.clone(),
            data: ManuallyDrop::new(data),
        });
        Self {
            inner: ManuallyDrop::new(inner),
        }
    }

    pub fn data(&self) -> &T {
        &self.inner.data
    }

    pub fn data_mut(&mut self) -> &mut T {
        &mut self.inner.data
    }

    pub fn into_data(mut self) -> T {
        unsafe {
            let mut inner = ManuallyDrop::take(&mut self.inner);
            forget(self);
            ManuallyDrop::take(&mut inner.data)
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.inner.engine
    }
}

pub(crate) struct StoreInner<T> {
    arena: StoreArena,
    engine: Engine,
    data: ManuallyDrop<T>,
}

impl<T> Drop for Store<T> {
    fn drop(&mut self) {
        unsafe {
            let externs = core::mem::take(&mut self.inner.arena.externs);
            let engine = self.inner.engine.clone();
            for item in &externs {
                match item {
                    ExternDefinedItem::Global(g) => {
                        self.inner.arena.globals[g.0 as usize].drop_manually()
                    }
                    ExternDefinedItem::Table(t) => {
                        self.inner.arena.tables[t.0 as usize].drop_manually()
                    }
                    ExternDefinedItem::Memory(m) => {
                        self.inner.arena.memories[m.0 as usize].drop_manually(&engine)
                    }
                    ExternDefinedItem::Func(f) => {
                        self.inner.arena.funcs[f.0 as usize].drop_manually()
                    }
                }
            }
            for inst in &mut self.inner.arena.instances {
                inst.as_mut().drop_manually();
                InstanceInner::dealloc(inst.as_mut())
            }
            ManuallyDrop::drop(&mut self.inner.data);
            ManuallyDrop::drop(&mut self.inner)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArenaID(NonZeroU32);

impl ArenaID {
    fn new() -> Self {
        static CURRENT: AtomicU32 = AtomicU32::new(1);
        let id = CURRENT.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        ArenaID(NonZeroU32::new(id).unwrap())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ArenaIdx(u32);

impl ArenaIdx {
    fn new(idx: usize) -> Self {
        ArenaIdx(idx.try_into().unwrap())
    }
}

pub struct StoreArena {
    arena_id: ArenaID,
    globals: Vec<VMGlobalInstance>,
    memories: Vec<VMMemoryInstance>,
    tables: Vec<VMTableInstance>,
    funcs: Vec<StoredFuncRef>,
    externrefs: Vec<StoredExternRef>,
    instances: Vec<InstanceHandle>,
    externs: Vec<ExternDefinedItem>,
}

unsafe impl Send for StoreArena {}
unsafe impl Sync for StoreArena {}

enum ExternDefinedItem {
    Global(ArenaIdx),
    Memory(ArenaIdx),
    Table(ArenaIdx),
    Func(ArenaIdx),
}

#[repr(C)]
pub struct Stored<T> {
    arena_id: ArenaID,
    index: ArenaIdx,
    _maker: PhantomData<fn() -> T>,
}

impl<T> Clone for Stored<T> {
    fn clone(&self) -> Self {
        Self {
            arena_id: self.arena_id,
            index: self.index,
            _maker: PhantomData,
        }
    }
}
impl<T> Copy for Stored<T> {}

impl<T> Debug for Stored<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Stored")
            .field("arena_id", &self.arena_id)
            .field("index", &self.index)
            .finish()
    }
}

impl<T> PartialEq for Stored<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.arena_id == other.arena_id && self.index == other.index
    }
}

impl<T> Stored<T> {
    fn new(arena_id: ArenaID, index: usize) -> Stored<T> {
        Stored {
            arena_id,
            index: ArenaIdx::new(index),
            _maker: PhantomData,
        }
    }

    #[inline]
    fn index(&self) -> usize {
        self.index.0 as usize
    }

    #[inline]
    fn id(&self) -> ArenaID {
        self.arena_id
    }

    #[inline]
    fn assert_belong_to(&self, arena: &StoreArena) {
        assert_eq!(self.id(), arena.id(), "Store ID mismatch")
    }

    pub(self) fn as_nonzero(&self) -> NonZeroU64 {
        unsafe {
            NonZeroU64::new(self.arena_id.0.get() as u64 | (self.index.0 as u64) << 32)
                .unwrap_unchecked()
        }
    }

    pub(self) fn from_nonzero(val: NonZeroU64) -> Self {
        let val = val.get();
        let arena_id = ArenaID(unsafe { NonZeroU32::new(val as u32).unwrap_unchecked() });
        let index = (val >> 32) as u32;
        Stored {
            arena_id,
            index: ArenaIdx(index),
            _maker: PhantomData,
        }
    }
}

pub trait StoredInArena: Sized {
    fn list(arena: &StoreArena) -> &Vec<Self>;
    fn list_mut(arena: &mut StoreArena) -> &mut Vec<Self>;
}

macro_rules! impl_stored_in_arena {
    ($($field: ident => $ty: ty),*) => {$(
        impl StoredInArena for $ty {
            #[inline]
            fn list(arena: &StoreArena) -> &Vec<Self> { &arena.$field }
            #[inline]
            fn list_mut(arena: &mut StoreArena) -> &mut Vec<Self> { &mut arena.$field }
        }
    )*}
}

impl_stored_in_arena! {
    globals => VMGlobalInstance,
    memories => VMMemoryInstance,
    tables => VMTableInstance,
    funcs => StoredFuncRef,
    externrefs => StoredExternRef,
    instances => InstanceHandle
}

impl StoreArena {
    pub fn new() -> Self {
        Self {
            arena_id: ArenaID::new(),
            globals: Vec::new(),
            memories: Vec::new(),
            tables: Vec::new(),
            funcs: Vec::new(),
            externrefs: Vec::new(),
            instances: Vec::new(),
            externs: Vec::new(),
        }
    }

    #[inline]
    pub fn id(&self) -> ArenaID {
        self.arena_id
    }

    fn next_id<T: StoredInArena>(&self) -> Stored<T> {
        Stored::new(self.arena_id, T::list(self).len())
    }

    pub fn insert<T: StoredInArena>(&mut self, item: T) -> Stored<T> {
        let id = self.next_id();
        let list = T::list_mut(self);
        list.push(item);
        id
    }

    pub fn contains<T: StoredInArena>(&mut self, stored: Stored<T>) -> bool {
        let result = stored.arena_id == self.arena_id;
        debug_assert!(stored.index() < T::list(self).len());
        result
    }
}

impl<T: StoredInArena> Index<Stored<T>> for StoreArena {
    type Output = T;

    #[inline]
    fn index(&self, index: Stored<T>) -> &Self::Output {
        // assert here to ensure index is valid
        index.assert_belong_to(self);
        unsafe { T::list(self).get_unchecked(index.index()) }
    }
}

impl<T: StoredInArena> IndexMut<Stored<T>> for StoreArena {
    #[inline]
    fn index_mut(&mut self, index: Stored<T>) -> &mut Self::Output {
        // assert here to ensure index is valid
        index.assert_belong_to(self);
        unsafe { T::list_mut(self).get_unchecked_mut(index.index()) }
    }
}

impl<'a, I, T> Index<I> for StoreContext<'a, T>
where
    StoreArena: Index<I>,
    <StoreArena as Index<I>>::Output: 'a,
{
    type Output = <StoreArena as Index<I>>::Output;

    #[inline]
    fn index<'b>(&'b self, index: I) -> &'a Self::Output {
        self.0.arena.index(index)
    }
}

impl<I, T> Index<I> for StoreContextMut<'_, T>
where
    StoreArena: Index<I>,
{
    type Output = <StoreArena as Index<I>>::Output;

    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        self.0.arena.index(index)
    }
}

impl<I, T> IndexMut<I> for StoreContextMut<'_, T>
where
    StoreArena: IndexMut<I>,
{
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        self.0.arena.index_mut(index)
    }
}
