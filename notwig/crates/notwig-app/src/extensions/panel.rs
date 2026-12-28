//! Runtime construction for extension packs.

use std::sync::Arc;

use teilbar::{Runtime, RuntimeConfig};

/// Builds the in-process runtime with the core pack declared by the host.
pub(crate) fn build_runtime(_root: &std::path::Path) -> Option<Arc<Runtime>> {
    use notwig_ext_core::PACK;
    Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, notwig_ext_core::build)
        .build()
        .ok()
        .map(Arc::new)
}
