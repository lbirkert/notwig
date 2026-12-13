//! Extension runtime builder and public API.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context as TaskContext, Poll, Waker};
use teilbar_ext::{
    ExtensionCallTrace, ExtensionContext, ExtensionError as ExtError, StateStore, TaskPoll,
};
use teilbar_ext::{
    ExtensionPack, ExtensionPackConfig, ExtensionPointDescriptor, PackRegistrations, PackStatus,
    RemoteTarget, RuntimeRequest,
};
use wasmtime::Module;

use crate::abi::ExtensionEngines;
use crate::call_state::RuntimeCallState;
use crate::compiled::{ExtensionInfo, LoadedExtension, LoadedExtensions};
use crate::context::RuntimeContextCalls;
use crate::entrypoint::{Entrypoint, InternalEntrypoint, NativeEntrypoint, WasmEntrypoint};
use crate::error::ExtensionError;
use crate::runtime_bridge::{SharedRuntime, new_runtime_bridge};
use crate::scheduler::ExtensionKey;

/// Configuration for an extension runtime.
#[derive(Debug, Clone, Default)]
pub struct RuntimeConfig {
    /// Accepted point ids. Empty accepts every id.
    pub point_allowlist: Vec<String>,
    /// Points owned by the application.
    pub points: Vec<ExtensionPointDescriptor>,
}

impl RuntimeConfig {
    fn allows(&self, id: &str) -> bool {
        self.point_allowlist.is_empty()
            || self.point_allowlist.iter().any(|allowed| {
                allowed == id
                    || allowed
                        .strip_suffix(".*")
                        .is_some_and(|prefix| id.starts_with(prefix))
            })
    }
}

/// Builds an extension runtime from independent sources.
pub struct RuntimeBuilder {
    config: RuntimeConfig,
    engines: Arc<ExtensionEngines>,
    calls: Arc<RuntimeCallState>,
    state: StateStore,
    next_key: u64,
    sources: Vec<Source>,
}

enum Source {
    Wasm {
        name: String,
        module: Module,
        key: ExtensionKey,
    },
    Native {
        name: String,
        path: PathBuf,
        key: ExtensionKey,
    },
    Internal {
        name: String,
        extension: Arc<teilbar_ext::Extension>,
        key: ExtensionKey,
    },
}

impl Source {
    fn name(&self) -> &str {
        match self {
            Self::Wasm { name, .. } | Self::Native { name, .. } | Self::Internal { name, .. } => {
                name
            }
        }
    }
}

impl RuntimeBuilder {
    /// Creates a builder with the given configuration.
    #[must_use]
    pub fn new(config: RuntimeConfig) -> Self {
        Self {
            config,
            engines: Arc::new(ExtensionEngines::new().expect("create wasm engine")),
            calls: Arc::new(RuntimeCallState::default()),
            state: StateStore::default(),
            next_key: 0,
            sources: Vec::new(),
        }
    }

    /// Publishes a value that extensions can access through `ExtensionContext::state::<T>()`.
    #[must_use]
    pub fn with_state<T: teilbar_ext::ExtensionState>(self, value: T) -> Self {
        self.state.set(value);
        self
    }

    /// Returns the runtime's shared state table.
    #[must_use]
    pub fn shared_state(&self) -> &StateStore {
        &self.state
    }

    fn key(&mut self) -> ExtensionKey {
        let key = ExtensionKey::from_raw(self.next_key);
        self.next_key += 1;
        key
    }

    /// Adds a WASM entrypoint from a file with an explicit pack name.
    pub fn add_wasm_named(
        mut self,
        name: impl Into<String>,
        path: impl AsRef<Path>,
    ) -> Result<Self, ExtensionError> {
        let path = path.as_ref();
        let module = Module::from_file(self.engines.engine(), path)
            .map_err(|error| ExtensionError::Wasm(error.to_string()))?;
        let key = self.key();
        self.sources.push(Source::Wasm {
            name: name.into(),
            module,
            key,
        });
        Ok(self)
    }

    /// Adds a WASM entrypoint from a file, named after the file stem.
    pub fn add_wasm(self, path: impl AsRef<Path>) -> Result<Self, ExtensionError> {
        let path = path.as_ref();
        let name = path.file_stem().map_or_else(
            || "wasm".to_owned(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        self.add_wasm_named(name, path)
    }

    /// Adds a WASM entrypoint from bytes.
    pub fn add_wasm_bytes(mut self, bytes: &[u8]) -> Result<Self, ExtensionError> {
        let module = Module::new(self.engines.engine(), bytes)
            .map_err(|error| ExtensionError::Wasm(error.to_string()))?;
        let key = self.key();
        self.sources.push(Source::Wasm {
            name: "bytes".to_owned(),
            module,
            key,
        });
        Ok(self)
    }

    /// Adds a native shared object with an explicit pack name.
    #[must_use]
    pub fn add_shared_object_named(
        mut self,
        name: impl Into<String>,
        path: impl AsRef<Path>,
    ) -> Self {
        let key = self.key();
        self.sources.push(Source::Native {
            name: name.into(),
            path: path.as_ref().to_owned(),
            key,
        });
        self
    }

    /// Adds a native shared object, named after the file stem.
    #[must_use]
    pub fn add_shared_object(self, path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        let name = path.file_stem().map_or_else(
            || "native".to_owned(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        self.add_shared_object_named(name, path)
    }

    /// Adds an in-process extension pack. Loader ids are opaque; names belong to containers.
    #[must_use]
    pub fn add_internal(
        mut self,
        config: ExtensionPackConfig,
        build: impl FnOnce(&mut ExtensionPack),
    ) -> Self {
        let name = config.name.to_owned();
        let mut pack = ExtensionPack::new();
        build(&mut pack);
        let key = self.key();
        self.sources.push(Source::Internal {
            name,
            extension: Arc::new(pack.into_runtime()),
            key,
        });
        self
    }

    /// Builds the runtime and resolves all declarations.
    pub fn build(mut self) -> Result<Runtime, ExtensionError> {
        let mut entrypoints: BTreeMap<ExtensionKey, Box<dyn Entrypoint>> = BTreeMap::new();
        let mut internal: BTreeMap<ExtensionKey, Arc<teilbar_ext::Extension>> = BTreeMap::new();
        let mut loaded = Vec::new();
        self.sources
            .sort_by(|left, right| left.name().cmp(right.name()));
        for source in self.sources.drain(..) {
            let (key, entrypoint) = match source {
                Source::Wasm { module, key, .. } => {
                    let id = key.get().to_string();
                    let entrypoint = WasmEntrypoint::new(
                        Arc::clone(&self.engines),
                        module,
                        Arc::clone(&self.calls),
                        id,
                    );
                    (key, Box::new(entrypoint) as Box<dyn Entrypoint>)
                }
                Source::Native { path, key, .. } => {
                    let entrypoint = NativeEntrypoint::new(&path, Arc::clone(&self.calls))?;
                    (key, Box::new(entrypoint) as Box<dyn Entrypoint>)
                }
                Source::Internal { extension, key, .. } => {
                    internal.insert(key, Arc::clone(&extension));
                    let entrypoint = InternalEntrypoint::new(extension);
                    (key, Box::new(entrypoint) as Box<dyn Entrypoint>)
                }
            };
            entrypoints.insert(key, entrypoint);
            loaded.push(LoadedExtension {
                key,
                enabled: true,
                runtime: None,
                points: Vec::new(),
                typed_implementations: Vec::new(),
                typed_interfaces: Vec::new(),
                replaces: Vec::new(),
                dependencies: Vec::new(),
                status: PackStatus::Loaded,
                error: None,
            });
        }

        // Pass 1: declarations.
        let mut points: BTreeMap<String, ExtensionPointDescriptor> = self
            .config
            .points
            .iter()
            .cloned()
            .map(|point| (point.id.clone(), point))
            .collect();
        for extension in &mut loaded {
            let registrations = entrypoints
                .get_mut(&extension.key)
                .expect("entrypoint")
                .registrations()?;
            let Some(registrations) = registrations else {
                continue;
            };
            extension.points = registrations.points;
            extension.replaces = registrations.replaces;
            extension.dependencies = registrations.dependencies;
        }
        let mut pass1_errors: Vec<String> = Vec::new();
        for extension in &loaded {
            for point in &extension.points {
                if !self.config.allows(&point.id) {
                    pass1_errors.push(format!("point {} is not allowed by the runtime", point.id));
                    continue;
                }
                if points.contains_key(&point.id) {
                    pass1_errors.push(format!("point {} was defined more than once", point.id));
                    continue;
                }
                points.insert(point.id.clone(), point.clone());
            }
        }
        if !pass1_errors.is_empty() {
            return Err(ExtensionError::Abi(pass1_errors.join("; ")));
        }

        // Pass 2: implementations.
        let mut by_implementation = BTreeMap::new();
        let mut targets: BTreeMap<(String, u64, u32), Vec<RemoteTarget>> = BTreeMap::new();
        for extension in &mut loaded {
            let registrations = entrypoints
                .get_mut(&extension.key)
                .expect("entrypoint")
                .registrations()?;
            let Some(registrations) = registrations else {
                continue;
            };
            extension.typed_interfaces = validate_interfaces(&registrations, &points)?;
            extension.typed_implementations = extension
                .typed_interfaces
                .iter()
                .map(|typed| typed.implementation_id.clone())
                .collect();
            for id in &extension.typed_implementations {
                by_implementation.insert(id.clone(), extension.key);
            }
            for typed in &extension.typed_interfaces {
                targets
                    .entry((typed.point.clone(), typed.hash, typed.abi_version))
                    .or_default()
                    .push(RemoteTarget::new(typed.implementation_id.clone(), 1));
                for family in &typed.families {
                    targets
                        .entry((family.clone(), typed.hash, typed.abi_version))
                        .or_default()
                        .push(RemoteTarget::new(typed.implementation_id.clone(), 1));
                }
            }
        }

        let mut pass2_errors: Vec<String> = Vec::new();
        for extension in &loaded {
            for point in &extension.dependencies {
                if !points.contains_key(point) {
                    pass2_errors.push(format!(
                        "extension {} depends on undefined extension point {}",
                        extension.key.get(),
                        point
                    ));
                }
            }
        }
        let mut clears: BTreeMap<String, usize> = BTreeMap::new();
        for extension in &loaded {
            for claimed in &extension.replaces {
                *clears.entry(claimed.clone()).or_default() += 1;
            }
        }
        for (point, count) in &clears {
            if *count > 1 {
                pass2_errors.push(format!(
                    "point {point} was cleared by {count} extension packs"
                ));
            }
        }
        for extension in &loaded {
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
                pass2_errors.push(format!(
                    "extension point {id} accepts {} to {} implementations, found {count}",
                    descriptor.min_count,
                    descriptor
                        .max_count
                        .map_or_else(|| "any".to_owned(), |max| max.to_string()),
                ));
            }
        }
        if !pass2_errors.is_empty() {
            return Err(ExtensionError::Abi(pass2_errors.join("; ")));
        }

        for ((point, hash, abi), entries) in &targets {
            self.calls
                .set_targets(point.clone(), *hash, *abi, entries.clone());
        }
        let infos = loaded
            .iter()
            .map(|extension| ExtensionInfo {
                key: extension.key,
                status: extension.status,
                error: extension.error.clone(),
            })
            .collect();
        let mut external_devices = BTreeMap::new();
        for entrypoint in entrypoints.values_mut() {
            for (type_id, instance) in entrypoint.devices()?.instances {
                external_devices.insert(type_id, instance);
            }
        }
        let by_key = loaded
            .into_iter()
            .map(|extension| (extension.key, Arc::new(extension)))
            .collect();
        for extension in internal.values() {
            extension.initialize_states(&self.state);
        }
        let context_calls = Arc::new(RuntimeContextCalls::new(
            Arc::clone(&self.calls),
            by_implementation.clone(),
            internal,
            self.state.clone(),
        ));
        let loaded = Arc::new(LoadedExtensions {
            by_key,
            by_implementation,
            targets,
            points,
            infos,
        });
        context_calls.set_external_devices(external_devices);
        context_calls.install_self();
        let runtime = new_runtime_bridge(Arc::clone(&loaded), Arc::clone(&self.calls), entrypoints);
        Ok(Runtime {
            loaded,
            runtime,
            context_calls,
        })
    }
}

fn validate_interfaces(
    registrations: &PackRegistrations,
    points: &BTreeMap<String, ExtensionPointDescriptor>,
) -> Result<Vec<teilbar_ext::TypedInterfaceDescriptor>, ExtensionError> {
    let mut seen = BTreeSet::new();
    let mut interfaces = Vec::new();
    for typed in &registrations.typed_interfaces {
        let point = points.get(&typed.point).ok_or_else(|| {
            ExtensionError::Abi(format!(
                "implementation {} targets unknown point {}",
                typed.implementation_id, typed.point
            ))
        })?;
        if point.hash.is_some_and(|hash| hash != typed.hash) {
            return Err(ExtensionError::Abi(format!(
                "implementation {} has a mismatched interface hash for point {}",
                typed.implementation_id, typed.point
            )));
        }
        if point
            .abi_version
            .is_some_and(|abi| abi != typed.abi_version)
        {
            return Err(ExtensionError::Abi(format!(
                "implementation {} has a mismatched ABI version for point {}",
                typed.implementation_id, typed.point
            )));
        }
        if !seen.insert(typed.implementation_id.clone()) {
            return Err(ExtensionError::Abi(format!(
                "duplicate implementation id {}",
                typed.implementation_id
            )));
        }
        interfaces.push(typed.clone());
    }
    Ok(interfaces)
}

/// A fully loaded extension runtime.
pub struct Runtime {
    loaded: Arc<LoadedExtensions>,
    runtime: SharedRuntime,
    context_calls: Arc<RuntimeContextCalls>,
}

impl Runtime {
    /// Creates a builder.
    #[must_use]
    pub fn builder(config: RuntimeConfig) -> RuntimeBuilder {
        RuntimeBuilder::new(config)
    }

    /// Returns one info entry per loaded extension.
    #[must_use]
    pub fn infos(&self) -> &[ExtensionInfo] {
        &self.loaded.infos
    }

    /// Returns the merged point table.
    #[must_use]
    pub fn points(&self) -> Vec<ExtensionPointDescriptor> {
        self.loaded.points()
    }

    /// Resolves the active targets of a typed point.
    #[must_use]
    pub fn targets(&self, point: &str, hash: u64, abi: u32) -> Vec<RemoteTarget> {
        self.loaded.targets(point, hash, abi)
    }

    /// Creates a root context for calling extensions from host code.
    ///
    /// Internal extensions are invoked directly; calls that cross into a WASM
    /// or native pack are suspended and resumed by [`Self::block_on`].
    /// Returns the state table shared with extensions.
    #[must_use]
    pub fn shared_state(&self) -> &StateStore {
        self.context_calls.shared_state()
    }

    pub fn context(&self) -> ExtensionContext {
        ExtensionContext::new(0, self.context_calls.clone(), 1)
    }

    /// Returns the shared per-frame extension call trace.
    #[must_use]
    pub fn call_trace(&self) -> Arc<ExtensionCallTrace> {
        self.context_calls.trace()
    }

    /// Drives a future to completion, pumping external calls as needed.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        let mut future: Pin<Box<F>> = Box::pin(future);
        let mut task_context = TaskContext::from_waker(Waker::noop());
        loop {
            match future.as_mut().poll(&mut task_context) {
                Poll::Ready(value) => return value,
                Poll::Pending => {
                    for (call, key, request) in self.context_calls.take_external() {
                        let reply = {
                            let mut runtime = self
                                .runtime
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                            runtime.start_root(key, request)
                        };
                        self.context_calls.complete(
                            call,
                            TaskPoll::from(reply.map_err(|error| ExtError::new(error.to_string()))),
                        );
                    }
                    std::thread::yield_now();
                }
            }
        }
    }

    /// Returns all registered real-time device descriptors.
    #[must_use]
    pub fn devices(&self) -> Vec<::teilbar_ext::DeviceDescriptor> {
        self.context_calls.device_descriptors()
    }

    /// Returns one device instance by stable type id.
    #[must_use]
    pub fn device_instance(
        &self,
        type_id: &str,
    ) -> Option<std::sync::Arc<std::sync::Mutex<Box<dyn ::teilbar_ext::DeviceExtension>>>> {
        self.context_calls.device_instance(type_id)
    }

    /// Sends raw UI asset bytes to every loaded extension.
    pub fn update_assets(&self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let mut runtime = self
            .runtime
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runtime.host_mut().update_assets(bytes)
    }

    /// Starts a root task and runs it to completion.
    pub fn start_root(
        &self,
        extension: ExtensionKey,
        request: RuntimeRequest,
    ) -> Result<Vec<u8>, ExtensionError> {
        let mut runtime = self
            .runtime
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runtime
            .start_root(extension, request)
            .map_err(|error| ExtensionError::Abi(error.to_string()))
    }
}
