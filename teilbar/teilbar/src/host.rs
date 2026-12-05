use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use teilbar_ext::{
    ExtensionPointDescriptor, PackInfo, PackManifest, PackSettings, PackStatus, RemoteTarget,
    RuntimeRequest, TypedInterfaceDescriptor, config,
};
use wasmtime::Module;

use crate::abi::{ExtensionEngines, ExtensionInstance as WasmInstance};
use crate::call_state::HostCallState;
use crate::compiled::{ExtensionRuntime, LoadedExtension, LoadedExtensions};
use crate::discovery::{self, DiscoveredExtension, DiscoveryFailure};
use crate::error::ExtensionError;
use crate::host_runtime::{self, HostRuntime};

/// Host configuration supplied by the application.
#[derive(Debug, Clone)]
pub struct HostConfig {
    /// Identity used for host-owned implementations.
    pub core_extension_id: String,
    /// Display name used for host-owned implementations.
    pub core_extension_name: String,
    /// Accepted point ids. Empty means accept every id. Entries may be exact
    /// ids or `prefix.*` patterns.
    pub point_allowlist: Vec<String>,
    /// Points declared by the host itself.
    pub points: Vec<ExtensionPointDescriptor>,
    /// Persisted per-extension settings.
    pub settings: BTreeMap<String, PackSettings>,
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            core_extension_id: "teilbar.core".into(),
            core_extension_name: "Teilbar Core".into(),
            point_allowlist: Vec::new(),
            points: Vec::new(),
            settings: BTreeMap::new(),
        }
    }
}

impl HostConfig {
    /// Returns whether `point_id` is accepted by the host.
    #[must_use]
    pub fn point_allowed(&self, point_id: &str) -> bool {
        self.point_allowlist.is_empty()
            || self.point_allowlist.iter().any(|entry| {
                entry.strip_suffix(".*").map_or_else(
                    || entry == point_id,
                    |prefix| point_id.starts_with(prefix) && point_id.len() > prefix.len(),
                )
            })
    }
}

/// Loaded extension registry and entry point for host integration.
pub struct ExtensionHost {
    loaded: Arc<LoadedExtensions>,
    runtime: HostRuntime,
}

impl ExtensionHost {
    /// Discovers and loads extensions under `root`.
    pub fn load(root: &Path, config: &HostConfig) -> Result<Self, ExtensionError> {
        let engines = Arc::new(ExtensionEngines::new()?);
        let calls = Arc::new(HostCallState::default());
        let report = discovery::discover(root)?;

        let mut infos = Vec::new();
        for failure in report.failures {
            infos.push(failure_info(failure, config));
        }

        let mut loaded_extensions = Vec::new();
        for discovered in report.extensions {
            if !config::is_enabled(&config.settings, &discovered.manifest.id) {
                loaded_extensions.push(LoadedExtension {
                    dir: discovered.dir,
                    manifest: discovered.manifest,
                    enabled: false,
                    runtime: None,
                    points: Vec::new(),
                    typed_implementations: Vec::new(),
                    typed_interfaces: Vec::new(),
                    replaces: Vec::new(),
                    dependencies: Vec::new(),
                    status: PackStatus::Disabled,
                    error: None,
                });
                continue;
            }
            match prepare_extension(&engines, &calls, discovered) {
                Ok(loaded) => loaded_extensions.push(loaded),
                Err((manifest, dir, error)) => loaded_extensions.push(LoadedExtension {
                    dir,
                    manifest,
                    enabled: true,
                    runtime: None,
                    points: Vec::new(),
                    typed_implementations: Vec::new(),
                    typed_interfaces: Vec::new(),
                    replaces: Vec::new(),
                    dependencies: Vec::new(),
                    status: PackStatus::Failed,
                    error: Some(error),
                }),
            }
        }

        // Pass 1: collect point declarations from every preload phase.
        let mut points: BTreeMap<String, ExtensionPointDescriptor> = config
            .points
            .iter()
            .cloned()
            .map(|point| (point.id.clone(), point))
            .collect();
        for extension in &mut loaded_extensions {
            if extension.status != PackStatus::Loaded {
                continue;
            }
            let Some(runtime) = &extension.runtime else {
                continue;
            };
            match preload_registrations(&engines, &calls, runtime, extension) {
                Ok(Some(registrations)) => {
                    extension.points = registrations.points;
                    extension.replaces = registrations.replaces;
                    extension.dependencies = registrations.dependencies;
                }
                Ok(None) => {}
                Err(error) => {
                    extension.status = PackStatus::Failed;
                    extension.error = Some(error.to_string());
                    extension.runtime = None;
                }
            }
        }
        for extension in &loaded_extensions {
            if extension.status != PackStatus::Loaded {
                continue;
            }
            for point in &extension.points {
                if !extension.manifest.id.is_empty()
                    && !point.id.starts_with(&format!("{}.", extension.manifest.id))
                    && !config.points.iter().any(|host| host.id == point.id)
                {
                    return Err(ExtensionError::Abi(format!(
                        "point {} is not prefixed by extension id {}",
                        point.id, extension.manifest.id
                    )));
                }
                if !config.point_allowed(&point.id) {
                    return Err(ExtensionError::Abi(format!(
                        "point {} is not allowed by the host",
                        point.id
                    )));
                }
                match points.get(&point.id) {
                    Some(existing) if existing != point => {
                        return Err(ExtensionError::Abi(format!(
                            "point {} was declared with a conflicting contract",
                            point.id
                        )));
                    }
                    Some(_) => {}
                    None => {
                        points.insert(point.id.clone(), point.clone());
                    }
                }
            }
        }

        // Pass 2: load implementations and validate typed interfaces.
        let mut by_id = BTreeMap::new();
        let mut by_implementation = BTreeMap::new();
        let mut targets: BTreeMap<(String, u64, u32), Vec<RemoteTarget>> = BTreeMap::new();
        for extension in &mut loaded_extensions {
            if extension.status != PackStatus::Loaded {
                continue;
            }
            match load_implementations(&engines, &calls, extension, &points) {
                Ok(Some(loaded)) => {
                    extension.typed_interfaces = loaded.typed_interfaces;
                    extension.typed_implementations = loaded.typed_implementations;
                }
                Ok(None) => {}
                Err(error) => {
                    extension.status = PackStatus::Failed;
                    extension.error = Some(error.to_string());
                    extension.runtime = None;
                    continue;
                }
            }
            for implementation in &extension.typed_implementations {
                by_implementation.insert(implementation.clone(), extension.manifest.id.clone());
            }
            for typed in &extension.typed_interfaces {
                targets
                    .entry((typed.point.clone(), typed.hash, typed.abi_version))
                    .or_default()
                    .push(RemoteTarget::new(typed.implementation_id.clone(), 1));
            }
        }
        // Every pack's registration data is now available, so dependency and
        // replace constraints can be resolved globally.
        for extension in &loaded_extensions {
            if extension.status != PackStatus::Loaded {
                continue;
            }
            for point in &extension.dependencies {
                if !points.contains_key(point) {
                    return Err(ExtensionError::Abi(format!(
                        "pack {} depends on undefined extension point {}",
                        extension.manifest.id, point
                    )));
                }
            }
        }
        for extension in &loaded_extensions {
            if extension.status != PackStatus::Loaded {
                continue;
            }
            for claimed in &extension.replaces {
                targets.retain(|(point, _, _), _| point != claimed);
                for typed in &extension.typed_interfaces {
                    if &typed.point == claimed {
                        targets
                            .entry((typed.point.clone(), typed.hash, typed.abi_version))
                            .or_default()
                            .push(RemoteTarget::new(typed.implementation_id.clone(), 1));
                    }
                }
            }
        }
        for (id, descriptor) in &points {
            let count: u32 = targets
                .iter()
                .filter(|((point, _, _), _)| point == id)
                .map(|(_, entries)| entries.len() as u32)
                .sum();
            if count < descriptor.min_count || descriptor.max_count.is_some_and(|max| count > max) {
                return Err(ExtensionError::Abi(format!(
                    "extension point {id} accepts {} to {} implementations, found {count}",
                    descriptor.min_count,
                    descriptor
                        .max_count
                        .map_or_else(|| "any".to_owned(), |max| max.to_string()),
                )));
            }
        }
        for extension in loaded_extensions {
            let extension = Arc::new(extension);
            infos.push(info_from(&extension, config));
            by_id.insert(extension.manifest.id.clone(), Arc::clone(&extension));
        }

        for ((point, hash, abi), entries) in &targets {
            calls.set_targets(point.clone(), *hash, *abi, entries.clone());
        }

        let loaded = Arc::new(LoadedExtensions {
            engines: Arc::clone(&engines),
            by_id,
            by_implementation,
            targets,
            points,
            infos,
        });
        let runtime = host_runtime::new_host_runtime(Arc::clone(&loaded), Arc::clone(&calls));
        Ok(Self { loaded, runtime })
    }

    /// Returns one info entry per discovered pack.
    #[must_use]
    pub fn infos(&self) -> &[PackInfo] {
        &self.loaded.infos
    }

    /// Returns the merged point table.
    #[must_use]
    pub fn points(&self) -> Vec<ExtensionPointDescriptor> {
        self.loaded.points()
    }

    /// Resolves the active targets of a typed point.
    #[must_use]
    pub fn targets(&self, point_id: &str, trait_hash: u64, abi_version: u32) -> Vec<RemoteTarget> {
        self.loaded.targets(point_id, trait_hash, abi_version)
    }

    /// Sends raw UI asset bytes to every loaded extension.
    pub fn update_assets(&self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let mut runtime = self
            .runtime
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runtime
            .host_mut()
            .update_assets(bytes)
            .map_err(|error| ExtensionError::Abi(error.to_string()))
    }

    /// Serializes and sends [`teilbar_ext::UiAssets`] to every loaded extension.
    #[cfg(feature = "ui")]
    pub fn update_ui_assets(&self, assets: &teilbar_ext::UiAssets) -> Result<(), ExtensionError> {
        let bytes = teilbar_ext::bitcode::serialize(assets)
            .map_err(|error| ExtensionError::Abi(format!("encode UI assets: {error}")))?;
        self.update_assets(&bytes)
    }

    /// Starts a root task on `extension_id` and runs it to completion.
    pub fn start_root(
        &self,
        extension_id: &str,
        request: RuntimeRequest,
    ) -> Result<Vec<u8>, ExtensionError> {
        let mut runtime = self
            .runtime
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runtime
            .start_root(extension_id, request)
            .map_err(|error| ExtensionError::Abi(error.to_string()))
    }
}

#[allow(clippy::result_large_err)]
fn prepare_extension(
    engines: &ExtensionEngines,
    calls: &Arc<HostCallState>,
    discovered: DiscoveredExtension,
) -> Result<LoadedExtension, (PackManifest, PathBuf, String)> {
    let manifest = discovered.manifest.clone();
    let dir = discovered.dir.clone();
    if discovered
        .entry_path
        .extension()
        .is_none_or(|ext| ext != "wasm")
    {
        return Err((
            manifest,
            dir,
            "native library loading is not implemented in this Teilbar build".into(),
        ));
    }
    let module = Module::from_file(engines.engine(), &discovered.entry_path)
        .map_err(|error| (manifest.clone(), dir.clone(), error.to_string()))?;
    // Validate that preload and load run at least once.
    WasmInstance::instantiate(engines.engine(), &module, &manifest.id, Arc::clone(calls))
        .map_err(|error| (manifest.clone(), dir.clone(), error.to_string()))?;
    Ok(LoadedExtension {
        dir,
        manifest,
        enabled: true,
        runtime: Some(ExtensionRuntime::Wasm(module)),
        points: Vec::new(),
        typed_implementations: Vec::new(),
        typed_interfaces: Vec::new(),
        replaces: Vec::new(),
        dependencies: Vec::new(),
        status: PackStatus::Loaded,
        error: None,
    })
}

fn preload_registrations(
    engines: &ExtensionEngines,
    calls: &Arc<HostCallState>,
    runtime: &ExtensionRuntime,
    extension: &LoadedExtension,
) -> Result<Option<teilbar_ext::PackRegistrations>, ExtensionError> {
    match runtime {
        ExtensionRuntime::Wasm(module) => {
            let mut instance = WasmInstance::instantiate_preload(
                engines.engine(),
                module,
                &extension.manifest.id,
                Arc::clone(calls),
            )?;
            instance.registrations()
        }
    }
}

struct LoadedImplementations {
    typed_implementations: Vec<String>,
    typed_interfaces: Vec<TypedInterfaceDescriptor>,
}

fn load_implementations(
    engines: &ExtensionEngines,
    calls: &Arc<HostCallState>,
    extension: &LoadedExtension,
    points: &BTreeMap<String, ExtensionPointDescriptor>,
) -> Result<Option<LoadedImplementations>, ExtensionError> {
    let Some(runtime) = &extension.runtime else {
        return Ok(None);
    };
    let mut instance = match runtime {
        ExtensionRuntime::Wasm(module) => WasmInstance::instantiate(
            engines.engine(),
            module,
            &extension.manifest.id,
            Arc::clone(calls),
        )?,
    };
    let Some(registrations) = instance.registrations()? else {
        return Ok(None);
    };
    let mut typed_implementations = Vec::new();
    let mut typed_interfaces = Vec::new();
    let mut seen = BTreeSet::new();
    for typed in registrations.typed_interfaces {
        let Some(point) = points.get(&typed.point) else {
            return Err(ExtensionError::Abi(format!(
                "implementation {} targets unknown point {}",
                typed.implementation_id, typed.point
            )));
        };
        if let Some(hash) = point.hash {
            if hash != typed.hash {
                return Err(ExtensionError::Abi(format!(
                    "implementation {} has a mismatched interface hash for point {}",
                    typed.implementation_id, typed.point
                )));
            }
        }
        if let Some(abi) = point.abi_version {
            if abi != typed.abi_version {
                return Err(ExtensionError::Abi(format!(
                    "implementation {} has a mismatched ABI version for point {}",
                    typed.implementation_id, typed.point
                )));
            }
        }
        if !seen.insert(typed.implementation_id.clone()) {
            return Err(ExtensionError::Abi(format!(
                "duplicate implementation id {}",
                typed.implementation_id
            )));
        }
        typed_implementations.push(typed.implementation_id.clone());
        typed_interfaces.push(typed);
    }
    Ok(Some(LoadedImplementations {
        typed_implementations,
        typed_interfaces,
    }))
}

fn failure_info(failure: DiscoveryFailure, config: &HostConfig) -> PackInfo {
    let id = failure.id.clone().unwrap_or_default();
    PackInfo {
        id: id.clone(),
        name: failure.name,
        vendor: String::new(),
        version: String::new(),
        description: None,
        image_path: None,
        capabilities: Vec::new(),
        status: PackStatus::Failed,
        enabled: config::is_enabled(&config.settings, &id),
        implementation_count: 0,
        targets: Vec::new(),
        installed_hash: None,
        error: Some(failure.error),
    }
}

fn info_from(extension: &LoadedExtension, config: &HostConfig) -> PackInfo {
    PackInfo {
        id: extension.manifest.id.clone(),
        name: extension.manifest.name.clone(),
        vendor: extension.manifest.vendor.clone(),
        version: extension.manifest.version.clone(),
        description: extension.manifest.description.clone(),
        image_path: extension
            .manifest
            .image
            .as_ref()
            .map(|image| extension.dir.join(image)),
        capabilities: extension.manifest.capabilities.clone(),
        status: extension.status,
        enabled: config::is_enabled(&config.settings, &extension.manifest.id),
        implementation_count: extension.typed_implementations.len(),
        targets: extension
            .manifest
            .entrypoints
            .iter()
            .map(|entry| entry.target.clone())
            .collect(),
        installed_hash: config
            .settings
            .get(&extension.manifest.id)
            .and_then(|settings| settings.installed_hash.clone()),
        error: extension.error.clone(),
    }
}
