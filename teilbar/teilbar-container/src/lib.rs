//! ZIP container format, directory discovery, and installation for extension packs.
//!
//! This crate is opt-in. The `teilbar` runtime itself takes extension sources
//! directly and does not depend on any container format.

mod archive;
mod discovery;
mod index;
mod install;
mod manifest;

pub use archive::{
    ExtensionArchive, MAX_ARCHIVE_BYTES, read_archive, read_extension_files, validate_extension_id,
};
pub use discovery::{DiscoveredExtension, DiscoveryFailure, discover};
pub use index::{PackIndexEntry, PackIndexUrl};
pub use install::{InstalledPack, install_pack_zip_bytes, install_pack_zip_file, uninstall};
pub use manifest::{
    CURRENT_MANIFEST_VERSION, ManifestError, PackEntryPoint, PackInclude, PackManifest,
};

/// Adds every supported entrypoint found under `root` to a `RuntimeBuilder`.
pub fn add_directory(
    mut builder: teilbar::RuntimeBuilder,
    root: &std::path::Path,
) -> Result<teilbar::RuntimeBuilder, teilbar::ExtensionError> {
    let report = discover(root)?;
    for discovered in report.extensions {
        if discovered
            .entry_path
            .extension()
            .is_some_and(|ext| ext == "wasm")
        {
            builder =
                builder.add_wasm_named(discovered.manifest.id.clone(), discovered.entry_path)?;
        } else {
            builder = builder
                .add_shared_object_named(discovered.manifest.id.clone(), discovered.entry_path);
        }
    }
    Ok(builder)
}
