use alloc::boxed::Box;
use core::{any::Any, ffi::c_void, num::NonZeroU64, panic::RefUnwindSafe, ptr::NonNull};

use super::{ArenaID, Stored};
use crate::{AsContext, AsContextMut, StoreContext, ValRaw};

pub struct StoredExternRef {
    inner: Box<dyn Any + Send + Sync + RefUnwindSafe + 'static>,
}

impl StoredExternRef {
    pub fn data(&self) -> &dyn Any {
        self.inner.as_ref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct ExternRef(Stored<StoredExternRef>);

#[test]
fn test_externref_size() {
    assert_eq!(
        core::mem::size_of::<ExternRef>(),
        core::mem::size_of::<usize>()
    );
    assert!(core::mem::align_of::<ExternRef>() <= core::mem::align_of::<usize>());
}

#[cfg(feature = "quickjs-wasm")]
#[derive(Debug, Clone, PartialEq, Copy)]
#[repr(C)]
pub struct CustomExternRef(NonZeroU64);

#[cfg(feature = "quickjs-wasm")]
impl CustomExternRef {
	pub fn new(val: usize) -> Self {
		unsafe {
			Self(NonZeroU64::new(val as _).unwrap_unchecked())
		}
    }

	pub fn data(&self) -> usize {
		self.0.get() as _
	}
}

#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(transparent)]
pub struct VMExternRef(pub Option<NonZeroU64>);

#[test]
fn test_vmexternref_size() {
    assert_eq!(
        core::mem::size_of::<VMExternRef>(),
        core::mem::size_of::<usize>()
    );
    assert!(core::mem::align_of::<VMExternRef>() <= core::mem::align_of::<usize>());
    assert_eq!(
        ValRaw::externref(VMExternRef(Some(1.try_into().unwrap()))),
        ValRaw::i64(1)
    )
}

impl From<Option<ExternRef>> for VMExternRef {
    fn from(val: Option<ExternRef>) -> Self {
        Self(val.map(|val| val.0.as_nonzero()))
    }
}

impl From<VMExternRef> for Option<ExternRef> {
    fn from(val: VMExternRef) -> Self {
        val.0.map(|val| ExternRef(Stored::from_nonzero(val)))
    }
}

#[cfg(feature = "quickjs-wasm")]
impl From<Option<CustomExternRef>> for VMExternRef {
	fn from(val: Option<CustomExternRef>) -> Self {
		Self(val.map(|val| val.0))
	}
}

#[cfg(feature = "quickjs-wasm")]
impl From<VMExternRef> for Option<CustomExternRef> {
	fn from(val: VMExternRef) -> Self {
        val.0.map(|val| CustomExternRef(val))
    }
}

impl ExternRef {
    pub fn new<T>(mut store: impl AsContextMut, val: T) -> Self
    where
        T: Any + Send + Sync + RefUnwindSafe + 'static,
    {
        let store = store.as_context_mut();
        let inner: Box<dyn Any + Send + Sync + RefUnwindSafe> = Box::new(val);
        let id = store.0.arena.insert(StoredExternRef { inner });
        Self(id)
    }

    pub fn data<'a, T: 'a>(&self, store: impl Into<StoreContext<'a, T>>) -> &'a dyn Any {
        let store = store.into();
        // workaround for lifetime issue
        unsafe {
            let r: *const StoredExternRef = &store[self.0];
            (*r).data()
        }
    }
}
