#![allow(dead_code)]
use std::collections::BTreeMap;
use std::sync::Arc;

use teilbar_ext::{ExtensionPointDescriptor, PackStatus, TypedInterfaceDescriptor};
use wasmtime::Module;

use crate::error::ExtensionError;
use crate::scheduler::ExtensionKey;

pub(crate) enum ExtensionRuntime {
    Wasm(Module),
}

impl ExtensionRuntime {
    pub(crate) fn preload(
        &self,
        engines: &crate::abi::ExtensionEngines,
        key: ExtensionKey,
    ) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(module) => {
                use crate::abi::ExtensionInstance;
                let _ = ExtensionInstance::instantiate_preload(
                    engines.engine(),
                    module,
                    &key.get().to_string(),
                    Arc::new(crate::call_state::RuntimeCallState::default()),
                )?;
                Ok(())
            }
        }
    }
}

pub(crate) struct LoadedExtension {
    pub key: ExtensionKey,
    pub(crate) enabled: bool,
    pub(crate) runtime: Option<ExtensionRuntime>,
    pub(crate) points: Vec<ExtensionPointDescriptor>,
    pub(crate) typed_implementations: Vec<String>,
    pub(crate) typed_interfaces: Vec<TypedInterfaceDescriptor>,
    pub(crate) replaces: Vec<String>,
    pub(crate) dependencies: Vec<String>,
    pub status: PackStatus,
    pub error: Option<String>,
}

pub(crate) struct LoadedExtensions {
    pub(crate) by_key: BTreeMap<ExtensionKey, Arc<LoadedExtension>>,
    pub(crate) by_implementation: BTreeMap<String, ExtensionKey>,
    pub(crate) targets: BTreeMap<(String, u64, u32), Vec<teilbar_ext::RemoteTarget>>,
    pub(crate) points: BTreeMap<String, ExtensionPointDescriptor>,
    pub(crate) infos: Vec<ExtensionInfo>,
}

#[derive(Debug, Clone)]
pub struct ExtensionInfo {
    pub key: ExtensionKey,
    pub status: PackStatus,
    pub error: Option<String>,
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
