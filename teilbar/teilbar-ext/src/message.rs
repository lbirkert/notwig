//! Typed messages used to invalidate extension caches.
//!
//! Messages are process-local notifications. Their identity is the concrete
//! message type plus a hash of the variant and its fields, so sending
//! `CommandMessage::Update("save")` does not invalidate a cache subscribed to
//! `CommandMessage::Update("render")`.

use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Stable identity of one typed message value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MessageKey {
    type_id: TypeId,
    value: u64,
}

impl MessageKey {
    /// Creates a message key from a concrete type and a value hash.
    #[must_use]
    pub fn new(type_id: TypeId, value: u64) -> Self {
        Self { type_id, value }
    }

    /// Returns the concrete message type.
    #[must_use]
    pub const fn type_id(self) -> TypeId {
        self.type_id
    }

    /// Returns the value hash produced by the derive macro.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.value
    }
}

/// A message that can invalidate caches.
///
/// Derive this trait with `#[derive(Message)]`. All payload fields must
/// implement [`std::hash::Hash`]; variant discriminants and field values form
/// the [`MessageKey`].
pub trait Message: Send + 'static {
    /// Returns the identity of this message value.
    fn message_key(&self) -> MessageKey;
}

/// Shared message revision table for one runtime.
#[derive(Debug, Clone, Default)]
pub struct MessageBus {
    inner: Arc<Mutex<HashMap<MessageKey, u64>>>,
}

impl MessageBus {
    /// Records one message and bumps its revision.
    pub fn send<M: Message>(&self, message: M) {
        let key = message.message_key();
        if let Ok(mut revisions) = self.inner.lock() {
            let revision = revisions.entry(key).or_default();
            *revision = revision.wrapping_add(1);
        }
    }

    /// Returns the current revision for one message key.
    #[must_use]
    pub fn revision(&self, key: MessageKey) -> u64 {
        self.inner
            .lock()
            .ok()
            .and_then(|revisions| revisions.get(&key).copied())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{Hash, Hasher};

    use super::{Message, MessageBus, MessageKey};

    #[derive(Debug, Hash)]
    enum TestMessage {
        Update(&'static str),
        Reload,
    }

    impl Message for TestMessage {
        fn message_key(&self) -> MessageKey {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            match self {
                Self::Update(id) => {
                    0_u64.hash(&mut hasher);
                    id.hash(&mut hasher);
                }
                Self::Reload => 1_u64.hash(&mut hasher),
            }
            MessageKey::new(std::any::TypeId::of::<Self>(), hasher.finish())
        }
    }

    #[test]
    fn messages_have_value_specific_revisions() {
        let bus = MessageBus::default();
        let save = TestMessage::Update("save").message_key();
        let render = TestMessage::Update("render").message_key();
        assert_eq!(bus.revision(save), 0);
        bus.send(TestMessage::Update("save"));
        bus.send(TestMessage::Reload);
        assert_eq!(bus.revision(save), 1);
        assert_eq!(bus.revision(TestMessage::Reload.message_key()), 1);
        assert_eq!(bus.revision(render), 0);
    }
}
