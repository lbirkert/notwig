use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use notwig_core::dsp::DeviceFactory;
use notwig_core::dsp::{DeviceSpec, DeviceUiSpec};
use notwig_ext_api::command::{CommandExtensionRequest, CommandExtensionResponse};
use notwig_ext_api::{
    ABI_VERSION, AudioSubEditorDescriptor, AudioSubEditorExtensionRequest,
    AudioSubEditorExtensionResponse, AudioSubEditorHost, BottomPanelDescriptor,
    BottomPanelExtensionRequest, BottomPanelExtensionResponse, BottomPanelHost, CommandContext,
    CommandDescriptor, CommandEffect, DevicePanelHost, EP_COMMANDS,
    EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, EP_NOTWIG_BOTTOM_PANEL, EP_NOTWIG_DEVICES, ExtensionInfo,
    ExtensionManifest, ExtensionPointDescriptor, ExtensionRegistrations, ExtensionSettings,
    ExtensionStatus, RemoteTarget, RuntimeRequest, target,
};
use wasmtime::Module;

use crate::abi::ExtensionEngines;
use crate::compiled::{ExtensionRuntime, LoadedExtension, LoadedExtensions};
use crate::contributions;
use crate::device::ExtensionDeviceFactory;
use crate::discovery::{self, DiscoveryFailure};
use crate::error::ExtensionError;
use crate::instance::ExtensionInstance;
use crate::native::NativeLibrary;
use crate::panel::ExtensionPanelHost;
use crate::sub_editor::ExtensionAudioSubEditorHost;

/// Loaded extension registry and entry point for host integration.
///
/// Load with [`ExtensionHost::load`], then use [`factory`](Self::factory) to
/// create audio processors and [`panel_host`](Self::panel_host) to draw device
/// panels. Loaded extensions are shared behind an `Arc`.
pub struct ExtensionHost {
    loaded: Arc<LoadedExtensions>,
    runtime: crate::host_runtime::HostRuntime,
}

impl ExtensionHost {
    /// Discovers and loads extensions under `root` using persisted settings.
    ///
    /// Failures are recorded as [`ExtensionInfo`] entries with
    /// [`ExtensionStatus::Failed`] instead of aborting the load. Disabled
    /// extensions are reported without being instantiated.
    pub fn load(
        root: &Path,
        settings: &BTreeMap<String, ExtensionSettings>,
    ) -> Result<Self, ExtensionError> {
        let engines = Arc::new(ExtensionEngines::new()?);
        let calls = Arc::new(crate::call_state::HostCallState::default());
        let report = discovery::discover(root)?;
        let mut by_id = BTreeMap::new();
        let mut by_implementation = BTreeMap::new();
        let mut targets: BTreeMap<(String, u64, u32), Vec<RemoteTarget>> = BTreeMap::new();
        let mut by_type = BTreeMap::new();
        let mut by_command = BTreeMap::new();
        let mut by_command_target = BTreeMap::new();
        let mut commands = BTreeMap::new();
        let mut audio_sub_editors = BTreeMap::new();
        let mut by_audio_sub_editor = BTreeMap::new();
        let mut by_audio_sub_editor_target = BTreeMap::new();
        let mut bottom_panels = BTreeMap::new();
        let mut by_bottom_panel = BTreeMap::new();
        let mut by_bottom_panel_target = BTreeMap::new();
        let mut points = BTreeMap::new();
        points.insert(
            EP_NOTWIG_DEVICES.id().to_owned(),
            ExtensionPointDescriptor {
                id: EP_NOTWIG_DEVICES.id().to_owned(),
                hash: None,
                abi_version: None,
            },
        );
        let mut infos = Vec::new();

        for failure in report.failures {
            infos.push(failure_info(failure, settings));
        }

        let mut pending = Vec::new();
        for discovered in report.extensions {
            let id = discovered.manifest.id.clone();
            if notwig_ext_api::config::is_enabled(settings, &id) {
                match prepare_enabled(&engines, discovered, Arc::clone(&calls)) {
                    Ok(prepared) => pending.push(Some(PendingExtension::Prepared(prepared))),
                    Err(failed) => pending.push(Some(PendingExtension::Loaded(*failed))),
                }
            } else {
                pending.push(Some(PendingExtension::Loaded(LoadedExtension {
                    dir: discovered.dir,
                    manifest: discovered.manifest,
                    enabled: false,
                    runtime: None,
                    specs: Vec::new(),
                    commands: Vec::new(),
                    command_targets: BTreeMap::new(),
                    audio_sub_editors: Vec::new(),
                    audio_sub_editor_targets: BTreeMap::new(),
                    bottom_panels: Vec::new(),
                    bottom_panel_targets: BTreeMap::new(),
                    points: Vec::new(),
                    typed_implementations: Vec::new(),
                    typed_interfaces: Vec::new(),
                    status: ExtensionStatus::Disabled,
                    error: None,
                })));
            }
        }

        // Preload every enabled extension before any load-phase registration
        // runs. A candidate that fails preload can fall back to the next target.
        for slot in &mut pending {
            let Some(item) = slot.take() else {
                continue;
            };
            *slot = Some(match item {
                PendingExtension::Loaded(loaded) => PendingExtension::Loaded(loaded),
                PendingExtension::Prepared(prepared) => {
                    match preload_prepared(&engines, prepared, Arc::clone(&calls)) {
                        Ok(prepared) => PendingExtension::Prepared(prepared),
                        Err(failed) => PendingExtension::Loaded(*failed),
                    }
                }
            });
        }

        let mut extensions = Vec::with_capacity(pending.len());
        for slot in pending {
            let Some(item) = slot else {
                continue;
            };
            extensions.push(match item {
                PendingExtension::Loaded(loaded) => loaded,
                PendingExtension::Prepared(prepared) => {
                    activate_prepared(&engines, prepared, Arc::clone(&calls))
                }
            });
        }

        for extension in extensions {
            let extension = Arc::new(extension);
            infos.push(info_from(&extension, settings));
            by_id.insert(extension.manifest.id.clone(), Arc::clone(&extension));
            if extension.status == ExtensionStatus::Loaded {
                for implementation in &extension.typed_implementations {
                    by_implementation.insert(implementation.clone(), extension.manifest.id.clone());
                }
                for typed in &extension.typed_interfaces {
                    targets
                        .entry((typed.point.clone(), typed.hash, typed.abi_version))
                        .or_default()
                        .push(RemoteTarget::new(typed.implementation_id.clone(), 1));
                }
                for spec in &extension.specs {
                    if by_type.contains_key(&spec.type_id) {
                        tracing::warn!(
                            type_id = %spec.type_id,
                            extension = %extension.manifest.id,
                            "duplicate extension device type id"
                        );
                    } else {
                        by_type.insert(spec.type_id.clone(), Arc::clone(&extension));
                    }
                }
                for command in &extension.commands {
                    if commands.contains_key(&command.id) {
                        tracing::warn!(
                            command = %command.id,
                            extension = %extension.manifest.id,
                            "duplicate extension command id"
                        );
                    } else {
                        commands.insert(command.id.clone(), command.clone());
                        by_command.insert(command.id.clone(), Arc::clone(&extension));
                    }
                }
                for (command_id, implementation_id) in &extension.command_targets {
                    by_command_target.insert(command_id.clone(), implementation_id.clone());
                }
                for (editor_id, implementation_id) in &extension.audio_sub_editor_targets {
                    by_audio_sub_editor_target.insert(editor_id.clone(), implementation_id.clone());
                }
                for (panel_id, implementation_id) in &extension.bottom_panel_targets {
                    by_bottom_panel_target.insert(panel_id.clone(), implementation_id.clone());
                }
                for point in &extension.points {
                    if points.contains_key(&point.id) {
                        tracing::warn!(
                            point = %point.id,
                            extension = %extension.manifest.id,
                            "duplicate extension point id"
                        );
                    } else {
                        points.insert(point.id.clone(), point.clone());
                    }
                }
                for panel in &extension.bottom_panels {
                    if bottom_panels.contains_key(&panel.id) {
                        tracing::warn!(
                            panel = %panel.id,
                            extension = %extension.manifest.id,
                            "duplicate extension bottom panel id"
                        );
                    } else {
                        bottom_panels.insert(panel.id.clone(), panel.clone());
                        by_bottom_panel.insert(panel.id.clone(), Arc::clone(&extension));
                    }
                }
                for editor in &extension.audio_sub_editors {
                    if audio_sub_editors.contains_key(&editor.id) {
                        tracing::warn!(
                            sub_editor = %editor.id,
                            extension = %extension.manifest.id,
                            "duplicate extension audio sub-editor id"
                        );
                    } else {
                        audio_sub_editors.insert(editor.id.clone(), editor.clone());
                        by_audio_sub_editor.insert(editor.id.clone(), Arc::clone(&extension));
                    }
                }
            }
        }

        for ((point, hash, abi), targets) in targets {
            calls.set_targets(point, hash, abi, targets);
        }
        let loaded = Arc::new(LoadedExtensions {
            engines,
            by_id,
            by_implementation,
            by_type,
            by_command,
            by_command_target,
            by_audio_sub_editor,
            by_audio_sub_editor_target,
            by_bottom_panel,
            by_bottom_panel_target,
            commands,
            audio_sub_editors,
            bottom_panels,
            points,
            infos,
        });
        let runtime =
            crate::host_runtime::new_host_runtime(Arc::clone(&loaded), Arc::clone(&calls));
        Ok(Self { loaded, runtime })
    }

    /// Returns the status of every discovered extension, including failures.
    #[must_use]
    pub fn infos(&self) -> &[ExtensionInfo] {
        &self.loaded.infos
    }

    /// Returns deduplicated device specs from all loaded extensions.
    #[must_use]
    pub fn specs(&self) -> Vec<DeviceSpec> {
        self.loaded.specs()
    }

    /// Returns resolved command descriptors in deterministic id order.
    #[must_use]
    pub fn commands(&self) -> Vec<CommandDescriptor> {
        self.loaded.commands()
    }

    /// Returns resolved audio-editor sub-editors from all loaded extensions.
    #[must_use]
    pub fn audio_sub_editors(&self) -> Vec<AudioSubEditorDescriptor> {
        self.loaded.audio_sub_editors()
    }

    /// Returns resolved bottom-panel descriptors.
    #[must_use]
    pub fn bottom_panels(&self) -> Vec<BottomPanelDescriptor> {
        self.loaded.bottom_panels()
    }

    /// Creates a host for extension-drawn bottom panels.
    #[must_use]
    pub fn bottom_panel_host(&self) -> Box<dyn BottomPanelHost> {
        Box::new(crate::bottom_panel::ExtensionBottomPanelHost::new(
            Arc::clone(&self.loaded),
            Arc::clone(&self.runtime),
        ))
    }

    /// Returns extension points declared by loaded extensions.
    #[must_use]
    pub fn extension_points(&self) -> Vec<ExtensionPointDescriptor> {
        self.loaded.points()
    }

    /// Executes a contributed command against a bounded context.
    pub fn execute_command(
        &self,
        id: &str,
        context: &CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        let extension = self
            .loaded
            .find_command(id)
            .ok_or_else(|| ExtensionError::UnknownCommand(id.to_owned()))?;
        if let Some(implementation_id) = self.loaded.by_command_target.get(id) {
            let trait_hash = EP_COMMANDS
                .hash()
                .ok_or_else(|| ExtensionError::Abi("command point is not typed".into()))?;
            let abi_version = EP_COMMANDS
                .abi_version()
                .ok_or_else(|| ExtensionError::Abi("command point is not typed".into()))?;
            let payload = notwig_ext_api::bitcode::serialize(&CommandExtensionRequest::execute {
                context: context.clone(),
            })
            .map_err(|error| ExtensionError::Abi(format!("encode command request: {error}")))?;
            let request = RuntimeRequest {
                target: RemoteTarget::new(implementation_id.clone(), 1),
                trait_hash,
                abi_version,
                method: "execute".to_owned(),
                payload,
            };
            let payload = self
                .runtime
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .start_root(&extension.manifest.id, request)
                .map_err(|error| ExtensionError::Abi(error.to_string()))?;
            let response: CommandExtensionResponse = notwig_ext_api::bitcode::deserialize(&payload)
                .map_err(|error| {
                    ExtensionError::Abi(format!("decode command response: {error}"))
                })?;
            let CommandExtensionResponse::execute(result) = response else {
                return Err(ExtensionError::Abi(
                    "command response method mismatch".into(),
                ));
            };
            return result.map_err(|error| ExtensionError::Abi(error.to_string()));
        }
        Err(ExtensionError::Abi(format!(
            "command `{id}` has no typed implementation target"
        )))
    }

    /// Returns `true` when a loaded extension provides `type_id`.
    #[must_use]
    pub fn has_type(&self, type_id: &str) -> bool {
        self.loaded.by_type.contains_key(type_id)
    }

    /// Creates a dynamic device factory for the loaded extensions.
    #[must_use]
    pub fn factory(&self) -> Arc<dyn DeviceFactory> {
        Arc::new(ExtensionDeviceFactory::new(Arc::clone(&self.loaded)))
    }

    /// Creates a panel host that keeps per-device UI state.
    #[must_use]
    pub fn panel_host(&self) -> Box<dyn DevicePanelHost> {
        Box::new(ExtensionPanelHost::new(Arc::clone(&self.loaded)))
    }

    /// Creates a host that keeps per-clip extension sub-editor UI state.
    #[must_use]
    pub fn audio_sub_editor_host(&self) -> Box<dyn AudioSubEditorHost> {
        Box::new(ExtensionAudioSubEditorHost::new(
            Arc::clone(&self.loaded),
            Arc::clone(&self.runtime),
        ))
    }
}

struct PreparedExtension {
    dir: PathBuf,
    manifest: ExtensionManifest,
    runtime: ExtensionRuntime,
    remaining: VecDeque<(String, PathBuf)>,
}

enum PendingExtension {
    Loaded(LoadedExtension),
    Prepared(PreparedExtension),
}

fn prepare_enabled(
    engines: &Arc<ExtensionEngines>,
    discovered: discovery::DiscoveredExtension,
    calls: Arc<crate::call_state::HostCallState>,
) -> Result<PreparedExtension, Box<LoadedExtension>> {
    let discovery::DiscoveredExtension {
        manifest,
        dir,
        candidates,
        ..
    } = discovered;
    let mut candidates: VecDeque<_> = candidates.into();
    let mut last_error = "no supported entrypoint".to_owned();
    while let Some((target, entry_path)) = candidates.pop_front() {
        match load_runtime(engines, &entry_path, &target, Arc::clone(&calls)) {
            Ok(runtime) => {
                return Ok(PreparedExtension {
                    dir,
                    manifest,
                    runtime,
                    remaining: candidates,
                });
            }
            Err(error) => {
                tracing::warn!(
                    extension = %manifest.id,
                    target = %target,
                    error = %error,
                    "extension entrypoint failed to load; trying the next target"
                );
                last_error = error.to_string();
            }
        }
    }
    Err(Box::new(failed(manifest, dir, last_error)))
}

fn preload_prepared(
    engines: &Arc<ExtensionEngines>,
    mut prepared: PreparedExtension,
    calls: Arc<crate::call_state::HostCallState>,
) -> Result<PreparedExtension, Box<LoadedExtension>> {
    loop {
        match prepared.runtime.preload(engines, &prepared.manifest.id) {
            Ok(()) => return Ok(prepared),
            Err(error) => {
                tracing::warn!(
                    extension = %prepared.manifest.id,
                    error = %error,
                    "extension preload failed; trying the next target"
                );
                if !advance_runtime(engines, &mut prepared, Arc::clone(&calls)) {
                    return Err(Box::new(failed(
                        prepared.manifest,
                        prepared.dir,
                        error.to_string(),
                    )));
                }
            }
        }
    }
}

fn activate_prepared(
    engines: &Arc<ExtensionEngines>,
    mut prepared: PreparedExtension,
    calls: Arc<crate::call_state::HostCallState>,
) -> LoadedExtension {
    let mut preloaded = true;
    loop {
        if !preloaded {
            if let Err(error) = prepared.runtime.preload(engines, &prepared.manifest.id) {
                tracing::warn!(
                    extension = %prepared.manifest.id,
                    error = %error,
                    "fallback extension preload failed; trying the next target"
                );
                if !advance_runtime(engines, &mut prepared, Arc::clone(&calls)) {
                    return failed(prepared.manifest, prepared.dir, error.to_string());
                }
                continue;
            }
        }
        match activate_candidate(
            engines,
            &prepared.runtime,
            &prepared.manifest,
            Arc::clone(&calls),
        ) {
            Ok((
                specs,
                resolved,
                typed_commands,
                typed_sub_editors,
                typed_bottom_panels,
                typed_interfaces,
            )) => {
                let mut commands = resolved.commands;
                let mut command_targets = BTreeMap::new();
                for (descriptor, implementation_id) in typed_commands {
                    command_targets.insert(descriptor.id.clone(), implementation_id);
                    commands.push(descriptor);
                }
                let mut audio_sub_editors = resolved.audio_sub_editors;
                let mut audio_sub_editor_targets = BTreeMap::new();
                for (descriptor, implementation_id) in typed_sub_editors {
                    audio_sub_editor_targets.insert(descriptor.id.clone(), implementation_id);
                    audio_sub_editors.push(descriptor);
                }
                let mut bottom_panels = resolved.bottom_panels;
                let mut bottom_panel_targets = BTreeMap::new();
                for (descriptor, implementation_id) in typed_bottom_panels {
                    bottom_panel_targets.insert(descriptor.id.clone(), implementation_id);
                    bottom_panels.push(descriptor);
                }
                let typed_implementations = typed_interfaces
                    .iter()
                    .map(|typed| typed.implementation_id.clone())
                    .collect();
                return LoadedExtension {
                    dir: prepared.dir,
                    manifest: prepared.manifest,
                    enabled: true,
                    runtime: Some(prepared.runtime),
                    specs,
                    commands,
                    command_targets,
                    audio_sub_editors,
                    audio_sub_editor_targets,
                    bottom_panels,
                    bottom_panel_targets,
                    points: resolved.points,
                    typed_implementations,
                    typed_interfaces,
                    status: ExtensionStatus::Loaded,
                    error: None,
                };
            }
            Err(error) => {
                tracing::warn!(
                    extension = %prepared.manifest.id,
                    error = %error,
                    "extension activation failed; trying the next target"
                );
                if !advance_runtime(engines, &mut prepared, Arc::clone(&calls)) {
                    return failed(prepared.manifest, prepared.dir, error);
                }
                preloaded = false;
            }
        }
    }
}

type ActivatedExtension = (
    Vec<DeviceSpec>,
    contributions::ResolvedContributions,
    Vec<(CommandDescriptor, String)>,
    Vec<(AudioSubEditorDescriptor, String)>,
    Vec<(BottomPanelDescriptor, String)>,
    Vec<notwig_ext_api::TypedInterfaceDescriptor>,
);

fn builtin_contract(id: &str) -> Option<(u64, u32)> {
    let (hash, abi) = if id == EP_COMMANDS.id() {
        (EP_COMMANDS.hash()?, EP_COMMANDS.abi_version()?)
    } else if id == EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.id() {
        (
            EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.hash()?,
            EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.abi_version()?,
        )
    } else if id == EP_NOTWIG_BOTTOM_PANEL.id() {
        (
            EP_NOTWIG_BOTTOM_PANEL.hash()?,
            EP_NOTWIG_BOTTOM_PANEL.abi_version()?,
        )
    } else {
        return None;
    };
    Some((hash, abi))
}

fn validate_contracts(registrations: &ExtensionRegistrations) -> Result<(), String> {
    for point in &registrations.points {
        match (point.hash, point.abi_version) {
            (Some(hash), Some(abi)) => {
                if abi != ABI_VERSION {
                    return Err(format!(
                        "point `{}` declares ABI {abi}, host requires {ABI_VERSION}",
                        point.id
                    ));
                }
                if let Some((expected_hash, expected_abi)) = builtin_contract(&point.id)
                    && (hash != expected_hash || abi != expected_abi)
                {
                    return Err(format!(
                        "point `{}` contract {:016x}/{abi} does not match host {:016x}/{expected_abi}",
                        point.id, hash, expected_hash
                    ));
                }
            }
            (None, None) => {}
            _ => {
                return Err(format!(
                    "point `{}` declares a partial hash/ABI contract",
                    point.id
                ));
            }
        }
    }
    for typed in &registrations.typed_interfaces {
        if typed.abi_version != ABI_VERSION {
            return Err(format!(
                "implementation `{}` declares ABI {}, host requires {ABI_VERSION}",
                typed.implementation_id, typed.abi_version
            ));
        }
        if let Some(point) = registrations
            .points
            .iter()
            .find(|point| point.id == typed.point)
            && (point.hash != Some(typed.hash) || point.abi_version != Some(typed.abi_version))
        {
            return Err(format!(
                "implementation `{}` contract does not match point `{}`",
                typed.implementation_id, typed.point
            ));
        }
        if let Some((expected_hash, expected_abi)) = builtin_contract(&typed.point)
            && (typed.hash != expected_hash || typed.abi_version != expected_abi)
        {
            return Err(format!(
                "implementation `{}` contract does not match host point `{}`",
                typed.implementation_id, typed.point
            ));
        }
    }
    Ok(())
}

fn activate_candidate(
    engines: &Arc<ExtensionEngines>,
    runtime: &ExtensionRuntime,
    manifest: &ExtensionManifest,
    calls: Arc<crate::call_state::HostCallState>,
) -> Result<ActivatedExtension, String> {
    runtime.load().map_err(|error| error.to_string())?;
    let mut instance =
        ExtensionInstance::instantiate_with_calls(runtime, engines, &manifest.id, calls)
            .map_err(|error| error.to_string())?;
    let registrations = instance
        .registrations()
        .map_err(|error| error.to_string())?;
    if let Some(registrations) = &registrations {
        validate_contracts(registrations)?;
    }
    let typed_interfaces = registrations
        .as_ref()
        .map(|registrations| registrations.typed_interfaces.clone())
        .unwrap_or_default();
    let resolved =
        contributions::resolve(manifest, registrations).map_err(|error| error.to_string())?;
    let command_hash = EP_COMMANDS
        .hash()
        .ok_or_else(|| "command point is not typed".to_owned())?;
    let command_abi = EP_COMMANDS
        .abi_version()
        .ok_or_else(|| "command point is not typed".to_owned())?;
    let mut typed_commands = Vec::new();
    for typed in typed_interfaces
        .iter()
        .filter(|typed| typed.point == EP_COMMANDS.id())
    {
        if typed.hash != command_hash || typed.abi_version != command_abi {
            return Err(format!(
                "command trait hash {:016x}/abi {} does not match host {:016x}/{}",
                typed.hash, typed.abi_version, command_hash, command_abi
            ));
        }
        let payload = notwig_ext_api::bitcode::serialize(&CommandExtensionRequest::descriptor)
            .map_err(|error| format!("encode command descriptor request: {error}"))?;
        let request = RuntimeRequest {
            target: RemoteTarget::new(typed.implementation_id.clone(), 1),
            trait_hash: typed.hash,
            abi_version: typed.abi_version,
            method: "descriptor".to_owned(),
            payload,
        };
        let payload = instance
            .run_task(&request)
            .map_err(|error| format!("query command descriptor: {error}"))?;
        let response: CommandExtensionResponse = notwig_ext_api::bitcode::deserialize(&payload)
            .map_err(|error| format!("decode command descriptor response: {error}"))?;
        let CommandExtensionResponse::descriptor(result) = response else {
            return Err("command descriptor response method mismatch".to_owned());
        };
        let mut descriptor =
            result.map_err(|error| format!("query command descriptor: {error}"))?;
        descriptor.extension_id = Some(manifest.id.clone());
        typed_commands.push((descriptor, typed.implementation_id.clone()));
    }
    let sub_editor_hash = EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR
        .hash()
        .ok_or_else(|| "audio sub-editor point is not typed".to_owned())?;
    let sub_editor_abi = EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR
        .abi_version()
        .ok_or_else(|| "audio sub-editor point is not typed".to_owned())?;
    let mut typed_sub_editors = Vec::new();
    for typed in typed_interfaces
        .iter()
        .filter(|typed| typed.point == EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.id())
    {
        if typed.hash != sub_editor_hash || typed.abi_version != sub_editor_abi {
            return Err(format!(
                "audio sub-editor trait hash {:016x}/abi {} does not match host {:016x}/{}",
                typed.hash, typed.abi_version, sub_editor_hash, sub_editor_abi
            ));
        }
        let payload =
            notwig_ext_api::bitcode::serialize(&AudioSubEditorExtensionRequest::descriptor)
                .map_err(|error| format!("encode sub-editor descriptor request: {error}"))?;
        let request = RuntimeRequest {
            target: RemoteTarget::new(typed.implementation_id.clone(), 1),
            trait_hash: typed.hash,
            abi_version: typed.abi_version,
            method: "descriptor".to_owned(),
            payload,
        };
        let payload = instance
            .run_task(&request)
            .map_err(|error| format!("query sub-editor descriptor: {error}"))?;
        let response: AudioSubEditorExtensionResponse =
            notwig_ext_api::bitcode::deserialize(&payload)
                .map_err(|error| format!("decode sub-editor descriptor response: {error}"))?;
        let AudioSubEditorExtensionResponse::descriptor(result) = response else {
            return Err("sub-editor descriptor response method mismatch".to_owned());
        };
        let mut descriptor =
            result.map_err(|error| format!("query sub-editor descriptor: {error}"))?;
        descriptor.extension_id = Some(manifest.id.clone());
        typed_sub_editors.push((descriptor, typed.implementation_id.clone()));
    }
    let bottom_panel_hash = EP_NOTWIG_BOTTOM_PANEL
        .hash()
        .ok_or_else(|| "bottom panel point is not typed".to_owned())?;
    let bottom_panel_abi = EP_NOTWIG_BOTTOM_PANEL
        .abi_version()
        .ok_or_else(|| "bottom panel point is not typed".to_owned())?;
    let mut typed_bottom_panels = Vec::new();
    for typed in typed_interfaces
        .iter()
        .filter(|typed| typed.point == EP_NOTWIG_BOTTOM_PANEL.id())
    {
        if typed.hash != bottom_panel_hash || typed.abi_version != bottom_panel_abi {
            return Err(format!(
                "bottom panel trait hash {:016x}/abi {} does not match host {:016x}/{}",
                typed.hash, typed.abi_version, bottom_panel_hash, bottom_panel_abi
            ));
        }
        let payload = notwig_ext_api::bitcode::serialize(&BottomPanelExtensionRequest::descriptor)
            .map_err(|error| format!("encode bottom panel descriptor request: {error}"))?;
        let request = RuntimeRequest {
            target: RemoteTarget::new(typed.implementation_id.clone(), 1),
            trait_hash: typed.hash,
            abi_version: typed.abi_version,
            method: "descriptor".to_owned(),
            payload,
        };
        let payload = instance
            .run_task(&request)
            .map_err(|error| format!("query bottom panel descriptor: {error}"))?;
        let response: BottomPanelExtensionResponse = notwig_ext_api::bitcode::deserialize(&payload)
            .map_err(|error| format!("decode bottom panel descriptor response: {error}"))?;
        let BottomPanelExtensionResponse::descriptor(result) = response else {
            return Err("bottom panel descriptor response method mismatch".to_owned());
        };
        let mut descriptor =
            result.map_err(|error| format!("query bottom panel descriptor: {error}"))?;
        descriptor.extension_id = Some(manifest.id.clone());
        typed_bottom_panels.push((descriptor, typed.implementation_id.clone()));
    }
    let mut specs = Vec::new();
    for device in &resolved.devices {
        let mut spec = instance
            .describe(&device.type_id)
            .map_err(|error| format!("describe device {}: {error}", device.type_id))?;
        if spec.type_id != device.type_id {
            return Err(format!(
                "device type mismatch: registered {}, described {}",
                device.type_id, spec.type_id
            ));
        }
        if matches!(spec.ui, DeviceUiSpec::Generic) {
            spec.ui = DeviceUiSpec::custom(format!("ext:{}", spec.type_id), None);
        }
        specs.push(spec);
    }
    Ok((
        specs,
        resolved,
        typed_commands,
        typed_sub_editors,
        typed_bottom_panels,
        typed_interfaces,
    ))
}

fn advance_runtime(
    engines: &Arc<ExtensionEngines>,
    prepared: &mut PreparedExtension,
    calls: Arc<crate::call_state::HostCallState>,
) -> bool {
    let mut last_error = None;
    while let Some((target, entry_path)) = prepared.remaining.pop_front() {
        match load_runtime(engines, &entry_path, &target, Arc::clone(&calls)) {
            Ok(runtime) => {
                prepared.runtime = runtime;
                return true;
            }
            Err(error) => {
                tracing::warn!(
                    extension = %prepared.manifest.id,
                    target = %target,
                    error = %error,
                    "extension entrypoint failed to load; trying the next target"
                );
                last_error = Some(error.to_string());
            }
        }
    }
    if let Some(error) = last_error {
        tracing::warn!(extension = %prepared.manifest.id, %error, "no remaining entrypoint");
    }
    false
}

fn load_runtime(
    engines: &ExtensionEngines,
    entry_path: &Path,
    target: &str,
    calls: Arc<crate::call_state::HostCallState>,
) -> Result<ExtensionRuntime, ExtensionError> {
    if target::is_wasm(target) {
        let wasm = std::fs::read(entry_path).map_err(|error| {
            ExtensionError::Io(format!("read {}: {error}", entry_path.display()))
        })?;
        if !wasm.starts_with(b"\0asm") {
            return Err(ExtensionError::Manifest(
                "entrypoint is not a wasm module".into(),
            ));
        }
        let engine = engines.engine();
        let module = Module::from_binary(engine, &wasm)
            .map_err(|error| ExtensionError::Wasm(format!("compile wasm: {error}")))?;
        Ok(ExtensionRuntime::Wasm(module))
    } else {
        NativeLibrary::load(entry_path, calls).map(ExtensionRuntime::Native)
    }
}

fn failed(
    manifest: notwig_ext_api::ExtensionManifest,
    dir: std::path::PathBuf,
    error: impl ToString,
) -> LoadedExtension {
    LoadedExtension {
        dir,
        manifest,
        enabled: true,
        runtime: None,
        specs: Vec::new(),
        commands: Vec::new(),
        command_targets: BTreeMap::new(),
        audio_sub_editors: Vec::new(),
        audio_sub_editor_targets: BTreeMap::new(),
        bottom_panels: Vec::new(),
        bottom_panel_targets: BTreeMap::new(),
        points: Vec::new(),
        typed_implementations: Vec::new(),
        typed_interfaces: Vec::new(),
        status: ExtensionStatus::Failed,
        error: Some(error.to_string()),
    }
}

fn info_from(
    extension: &LoadedExtension,
    settings: &BTreeMap<String, ExtensionSettings>,
) -> ExtensionInfo {
    let image_path = extension.manifest.image.as_ref().and_then(|image| {
        let path = extension.dir.join(image);
        path.is_file().then_some(path)
    });
    let installed_hash = settings
        .get(&extension.manifest.id)
        .and_then(|settings| settings.installed_hash.clone());
    ExtensionInfo {
        id: extension.manifest.id.clone(),
        name: extension.manifest.name.clone(),
        vendor: extension.manifest.vendor.clone(),
        version: extension.manifest.version.clone(),
        description: extension.manifest.description.clone(),
        image_path,
        capabilities: extension.manifest.capabilities.clone(),
        status: extension.status,
        enabled: extension.enabled,
        device_count: if extension.specs.is_empty() {
            extension.manifest.devices.len()
        } else {
            extension.specs.len()
        },
        targets: extension
            .manifest
            .entrypoints
            .iter()
            .map(|entry| entry.target.clone())
            .collect(),
        installed_hash,
        error: extension.error.clone(),
    }
}

fn failure_info(
    failure: DiscoveryFailure,
    settings: &BTreeMap<String, ExtensionSettings>,
) -> ExtensionInfo {
    let installed_hash = failure
        .id
        .as_ref()
        .and_then(|id| settings.get(id))
        .and_then(|settings| settings.installed_hash.clone());
    ExtensionInfo {
        id: failure.id.unwrap_or_else(|| failure.name.clone()),
        name: failure.name,
        vendor: String::new(),
        version: String::new(),
        description: None,
        image_path: None,
        capabilities: Vec::new(),
        status: ExtensionStatus::Failed,
        enabled: true,
        device_count: 0,
        targets: Vec::new(),
        installed_hash,
        error: Some(failure.error),
    }
}
