#![allow(dead_code)]
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use teilbar_ext::{
    ExtensionPointDescriptor, PackInfo, PackManifest, PackStatus, TypedInterfaceDescriptor,
};
use wasmtime::Module;

use crate::abi::ExtensionEngines;
use crate::error::ExtensionError;

pub(crate) enum ExtensionRuntime {
    Wasm(Module),
}

impl ExtensionRuntime {
    pub(crate) fn preload(
        &self,
        engines: &ExtensionEngines,
        extension_id: &str,
    ) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(module) => {
                use crate::abi::ExtensionInstance;
                let _ = ExtensionInstance::instantiate_preload(
                    engines.engine(),
                    module,
                    extension_id,
                    Arc::new(crate::call_state::HostCallState::default()),
                )?;
                Ok(())
            }
        }
    }
}

pub(crate) struct LoadedExtension {
    pub(crate) dir: PathBuf,
    pub(crate) manifest: PackManifest,
    pub(crate) enabled: bool,
    pub(crate) runtime: Option<ExtensionRuntime>,
    pub(crate) points: Vec<ExtensionPointDescriptor>,
    pub(crate) typed_implementations: Vec<String>,
    pub(crate) typed_interfaces: Vec<TypedInterfaceDescriptor>,
    pub(crate) replaces: Vec<String>,
    pub(crate) dependencies: Vec<String>,
    pub(crate) status: PackStatus,
    pub(crate) error: Option<String>,
}

pub(crate) struct LoadedExtensions {
    pub(crate) engines: Arc<ExtensionEngines>,
    pub(crate) by_id: BTreeMap<String, Arc<LoadedExtension>>,
    pub(crate) by_implementation: BTreeMap<String, String>,
    pub(crate) targets: BTreeMap<(String, u64, u32), Vec<teilbar_ext::RemoteTarget>>,
    pub(crate) points: BTreeMap<String, ExtensionPointDescriptor>,
    pub(crate) infos: Vec<PackInfo>,
}

impl LoadedExtensions {
    pub(crate) fn points(&self) -> Vec<ExtensionPointDescriptor> {
        self.points.values().cloned().collect()
    }

    pub(crate) fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Vec<teilbar_ext::RemoteTarget> {
        self.targets
            .get(&(point_id.to_owned(), trait_hash, abi_version))
            .cloned()
            .unwrap_or_default()
    }
}
