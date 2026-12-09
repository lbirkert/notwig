//! Reading Teilbar packs from ZIP bytes or extracted browser files.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::Path;

use teilbar_ext::PackManifest;
use zip::ZipArchive;

use crate::WebError;

/// A browser-ready Teilbar pack and its WASM entrypoint.
#[derive(Clone)]
pub struct BrowserPack {
    manifest: PackManifest,
    files: BTreeMap<String, Vec<u8>>,
    wasm: Vec<u8>,
}

impl BrowserPack {
    /// Reads a pack from ZIP bytes.
    pub fn from_zip(bytes: &[u8]) -> Result<Self, WebError> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))
            .map_err(|error| WebError::new(format!("read pack archive: {error}")))?;
        let mut files = BTreeMap::new();
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|error| WebError::new(format!("read pack entry: {error}")))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_owned();
            let mut bytes = Vec::new();
            entry
                .read_to_end(&mut bytes)
                .map_err(|error| WebError::new(format!("read {name}: {error}")))?;
            files.insert(name, bytes);
        }
        Self::from_files(files)
    }

    /// Reads a pack from an already extracted file tree.
    pub fn from_files(files: BTreeMap<String, Vec<u8>>) -> Result<Self, WebError> {
        let manifest_bytes = files
            .get("pack.json")
            .ok_or_else(|| WebError::new("pack.json is missing"))?;
        let manifest: PackManifest = serde_json::from_slice(manifest_bytes)
            .map_err(|error| WebError::new(format!("parse pack.json: {error}")))?;
        manifest
            .validate()
            .map_err(|error| WebError::new(error.to_string()))?;
        let entry = manifest
            .entry_for(|target| target == "wasm")
            .or_else(|| manifest.entrypoints.first())
            .ok_or_else(|| WebError::new("pack has no wasm entrypoint"))?;
        let path = Path::new(&entry.entrypoint);
        if path.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        }) {
            return Err(WebError::new("entrypoint must stay inside the pack"));
        }
        let wasm = files
            .get(&entry.entrypoint)
            .ok_or_else(|| WebError::new("wasm entrypoint is missing"))?
            .clone();
        if !wasm.starts_with(b"\0asm") {
            return Err(WebError::new("entrypoint is not a wasm module"));
        }
        Ok(Self {
            manifest,
            files,
            wasm,
        })
    }

    pub fn manifest(&self) -> &PackManifest {
        &self.manifest
    }

    pub fn files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.files
    }

    pub fn browser_wasm(&self) -> &[u8] {
        &self.wasm
    }

    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    pub fn name(&self) -> &str {
        &self.manifest.name
    }

    pub fn version(&self) -> &str {
        &self.manifest.version
    }

    pub fn image(&self) -> Option<&Vec<u8>> {
        self.manifest
            .image
            .as_deref()
            .and_then(|path| self.files.get(path))
    }
}
