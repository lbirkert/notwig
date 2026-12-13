//! Extension-local cached values and message subscriptions.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::panic::Location;
use std::sync::{Arc, Mutex};

use crate::message::{Message, MessageKey};
use crate::task::ExtensionContext;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    scope: String,
    file: &'static str,
    line: u32,
    column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SubscriptionKey {
    cache: CacheKey,
    file: &'static str,
    line: u32,
    column: u32,
    message: MessageKey,
}

#[derive(Debug)]
struct CacheSlot {
    value: Arc<dyn Any + Send + Sync>,
}

/// Persistent cache storage owned by one extension instance.
///
/// The store lives for the extension generation. Rebuilding an extension
/// creates a fresh store, so every cache starts empty after a reload.
#[derive(Debug, Clone, Default)]
pub struct ExtensionCache {
    inner: Arc<Mutex<CacheInner>>,
}

#[derive(Debug, Default)]
struct CacheInner {
    values: HashMap<CacheKey, CacheSlot>,
    observed: HashMap<SubscriptionKey, u64>,
}

impl ExtensionCache {
    fn get<T>(&self, key: &CacheKey) -> Option<T>
    where
        T: Clone + Send + Sync + 'static,
    {
        let inner = self.inner.lock().ok()?;
        let slot = inner.values.get(key)?;
        let value = slot.value.clone().downcast::<T>().ok()?;
        Some((*value).clone())
    }

    fn set<T>(&self, key: CacheKey, value: T)
    where
        T: Send + Sync + 'static,
    {
        if let Ok(mut inner) = self.inner.lock() {
            inner.values.insert(
                key,
                CacheSlot {
                    value: Arc::new(value),
                },
            );
        }
    }

    fn observe(&self, key: SubscriptionKey, revision: u64) -> bool {
        let Ok(mut inner) = self.inner.lock() else {
            return false;
        };
        match inner.observed.insert(key, revision) {
            None => false,
            Some(previous) => revision != previous,
        }
    }
}

type ActiveCache = Option<CacheKey>;

thread_local! {
    static CURRENT_CACHE: RefCell<ActiveCache> = const { RefCell::new(None) };
}

fn with_current_cache<R>(key: CacheKey, f: impl FnOnce() -> R) -> R {
    let previous = CURRENT_CACHE.with(|current| current.replace(Some(key)));
    let result = f();
    CURRENT_CACHE.with(|current| {
        *current.borrow_mut() = previous;
    });
    result
}

fn current_cache() -> Option<CacheKey> {
    CURRENT_CACHE.with(|current| current.borrow().clone())
}

impl ExtensionContext {
    /// Returns a cached value, computing or recomputing it when invalidated.
    ///
    /// `compute` runs when the cache is empty or the invalidation closure
    /// returns `true`. The invalidation closure receives the current value and
    /// runs on every cache call. Cached values must be cloneable.
    #[track_caller]
    pub fn cache<'a, T, C, F, I>(
        &'a self,
        compute: C,
        invalidate: I,
    ) -> impl Future<Output = T> + Send + 'a
    where
        T: Clone + Send + Sync + 'static,
        C: FnOnce() -> F + Send + 'a,
        F: Future<Output = T> + Send + 'a,
        I: Fn(&T) -> bool + Send + 'a,
    {
        let store = self.cache_store.clone();
        let location = Location::caller();
        let key = CacheKey {
            scope: self.cache_scope.clone(),
            file: location.file(),
            line: location.line(),
            column: location.column(),
        };
        async move {
            let Some(store) = store else {
                return compute().await;
            };

            if let Some(value) = store.get::<T>(&key) {
                let invalidated = with_current_cache(key.clone(), || invalidate(&value));
                if !invalidated {
                    return value;
                }
            }

            let value = compute().await;
            store.set(key, value.clone());
            value
        }
    }

    /// Sends a typed cache-invalidation message to the current runtime.
    pub fn send<M: Message>(&self, message: M) {
        if let Some(bus) = &self.messages {
            bus.send(message);
        }
    }

    /// Returns `true` when `message` has been sent since this subscription's
    /// previous call.
    ///
    /// Call this from a cache invalidation closure. The first call establishes
    /// the subscription at the current revision and returns `false`.
    #[track_caller]
    pub fn on<M: Message>(&self, message: M) -> bool {
        let Some(store) = &self.cache_store else {
            return false;
        };
        let Some(bus) = &self.messages else {
            return false;
        };
        let Some(cache) = current_cache() else {
            return false;
        };
        let location = Location::caller();
        let key = SubscriptionKey {
            cache,
            file: location.file(),
            line: location.line(),
            column: location.column(),
            message: message.message_key(),
        };
        store.observe(key, bus.revision(message.message_key()))
    }
}

#[cfg(test)]
mod tests {
    use std::hash::Hasher;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::message::{Message, MessageKey};
    use crate::{Extension, LocalRuntimeCalls, block_on};

    use super::*;

    #[derive(Debug, Hash)]
    enum TestMessage {
        Update(&'static str),
    }

    impl Message for TestMessage {
        fn message_key(&self) -> MessageKey {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            match self {
                Self::Update(id) => {
                    0_u64.hash(&mut hasher);
                    id.hash(&mut hasher);
                }
            }
            MessageKey::new(std::any::TypeId::of::<Self>(), hasher.finish())
        }
    }

    #[test]
    fn caches_until_a_subscribed_message_arrives() {
        fn read(cx: &crate::ExtensionContext, computes: &AtomicUsize) -> u32 {
            block_on(cx.cache(
                || {
                    computes.fetch_add(1, Ordering::Relaxed);
                    std::future::ready(7_u32)
                },
                |_| cx.on(TestMessage::Update("render")),
            ))
        }

        let extension = Extension::new().into_shared();
        let cx = extension.root_cx(Arc::new(LocalRuntimeCalls::default()), 1);
        let computes = AtomicUsize::new(0);

        assert_eq!(read(&cx, &computes), 7);
        assert_eq!(computes.load(Ordering::Relaxed), 1);

        assert_eq!(read(&cx, &computes), 7);
        assert_eq!(computes.load(Ordering::Relaxed), 1);

        cx.send(TestMessage::Update("render"));
        assert_eq!(read(&cx, &computes), 7);
        assert_eq!(computes.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn compute_may_borrow_the_context() {
        let extension = Extension::new().into_shared();
        let cx = extension.root_cx(Arc::new(LocalRuntimeCalls::default()), 1);
        let value = block_on(cx.cache(
            || async { cx.task_id() as u32 },
            |_| cx.on(TestMessage::Update("borrowed")),
        ));
        assert_eq!(value, 0);
    }
}
