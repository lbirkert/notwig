//! Identity of one extension pack.

/// Stable identity of an extension pack, declared as a constant in the pack crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionPackConfig {
    /// Stable pack id, used as the namespace for extension point ids.
    pub id: &'static str,
    /// Human-readable pack name.
    pub name: &'static str,
    /// Author namespace.
    pub author: &'static str,
}
