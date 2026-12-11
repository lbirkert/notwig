//! Runtime construction for extension packs.

use std::sync::Arc;

use teilbar::{Runtime, RuntimeConfig};

/// Builds a runtime with the panel points declared by the host.
pub(crate) fn build_runtime(root: &std::path::Path) -> Option<Arc<Runtime>> {
    use notwig_ext_core::PACK;
    let builder =
        Runtime::builder(RuntimeConfig::default()).add_internal(PACK, notwig_ext_core::build);
    let builder = teilbar_container::add_directory(builder, root).ok()?;
    builder.build().ok().map(Arc::new)
}
