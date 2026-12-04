//! Extension build and packing.
//!
//! `source` finds the extension root and reads Cargo metadata, `compile`
//! drives per-target Cargo builds, `pack` writes ZIPs, and `paths` owns
//! the pack-relative path and file-name rules. The public functions are
//! re-exported here.

mod compile;
mod pack;
mod paths;
mod source;

pub use compile::build_entrypoint;
pub use pack::{PackEntry, pack_entries, pack_extension, pack_targets};
