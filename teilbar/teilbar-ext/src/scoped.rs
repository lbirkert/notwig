//! Scoped, borrowed host state for in-process extension calls.
//!
//! `SharedState` holds owned `'static` values. Some host state (for example a
//! UI frame view) is borrowed and cannot be owned by the runtime. This module
//! installs such a reference for the duration of one call and lets the callee
//! recover it through a stable key. All pointer handling lives here; callers
//! use the safe [`with_scoped`] / [`scoped_mut`] functions.

#![allow(unsafe_code)]

use std::any::TypeId;
use std::cell::Cell;

/// Blanket adapter that exposes any host value as a scoped pointer.
pub trait Scoped {
    fn scoped_ptr(&mut self) -> *mut ();
}

impl<T> Scoped for T {
    fn scoped_ptr(&mut self) -> *mut () {
        std::ptr::from_mut(self).cast()
    }
}

struct Entry {
    key: TypeId,
    ptr: *mut (),
}

thread_local! {
    static ENTRY: Cell<Option<Entry>> = const { Cell::new(None) };
}

/// Installs `value` under `key` for the duration of `draw`.
pub fn with_scoped<R>(key: TypeId, value: &mut impl Scoped, draw: impl FnOnce() -> R) -> R {
    let ptr = value.scoped_ptr();
    with_scoped_ptr(key, ptr, draw)
}

/// Installs a raw pointer under `key` for the duration of `draw`.
///
/// The pointer must stay valid until `draw` returns.
pub fn with_scoped_ptr<R>(key: TypeId, ptr: *mut (), draw: impl FnOnce() -> R) -> R {
    ENTRY.with(|slot| {
        let previous = slot.replace(Some(Entry { key, ptr }));
        let result = draw();
        slot.set(previous);
        result
    })
}

/// Reads the value installed under `key` as `&mut T`.
///
/// Returns `None` when no matching value is installed. The caller must use the
/// same `T` that was passed to [`with_scoped`]; `key` is a stable marker type
/// owned by the host contract.
pub fn scoped_mut<T, R>(key: TypeId, use_value: impl FnOnce(&mut T) -> R) -> Option<R> {
    ENTRY.with(|slot| {
        let entry = slot.take()?;
        slot.set(Some(Entry {
            key: entry.key,
            ptr: entry.ptr,
        }));
        if entry.key != key {
            return None;
        }
        // SAFETY: `entry.ptr` was produced by `Scoped::scoped_ptr` from the
        // value installed by `with_scoped` under the same key, and is only
        // dereferenced while that call is active on this thread.
        let value = unsafe { &mut *entry.ptr.cast::<T>() };
        Some(use_value(value))
    })
}

#[cfg(test)]
mod tests {
    use super::{scoped_mut, with_scoped};
    use std::any::TypeId;

    struct Key;

    #[test]
    fn exposes_a_borrowed_value_only_inside_the_scope() {
        let mut value = 41_i32;
        with_scoped(TypeId::of::<Key>(), &mut value, || {
            assert_eq!(scoped_mut::<i32, _>(TypeId::of::<Key>(), |v| *v), Some(41));
            scoped_mut::<i32, _>(TypeId::of::<Key>(), |v| *v += 1);
        });
        assert_eq!(value, 42);
        assert!(scoped_mut::<i32, _>(TypeId::of::<Key>(), |_| ()).is_none());
    }

    #[test]
    fn ignores_a_mismatched_key() {
        struct Other;
        let mut value = 7_i32;
        with_scoped(TypeId::of::<Other>(), &mut value, || {
            assert!(scoped_mut::<i32, _>(TypeId::of::<Key>(), |_| ()).is_none());
        });
    }
}
