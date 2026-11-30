use std::collections::BTreeMap;
use std::sync::Arc;

use crate::call_state::HostCallState;
use crate::contributions;
use crate::error::ExtensionError;
use crate::web::compiled::{WebLoadedExtension, WebLoadedExtensions};
use crate::web::device::WebExtensionDeviceFactory;
use crate::web::host_runtime::{WebRuntime, new_web_runtime};
use crate::web::instance::WebExtensionInstance;
use crate::web::package::WebExtensionPackage;
use crate::web::panel::WebExtensionPanelHost;
use crate::web::sub_editor::WebExtensionAudioSubEditorHost;
use notwig_core::dsp::{DeviceFactory, DeviceSpec, DeviceUiSpec};
use notwig_ext_api::command::{CommandExtensionRequest, CommandExtensionResponse};
use notwig_ext_api::{
    AudioSubEditorDescriptor, AudioSubEditorExtensionRequest, AudioSubEditorExtensionResponse,
    AudioSubEditorHost, BottomPanelDescriptor, BottomPanelExtensionRequest,
    BottomPanelExtensionResponse, BottomPanelHost, CommandContext, CommandDescriptor,
    CommandEffect, DevicePanelHost, EP_COMMANDS, EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR,
    EP_NOTWIG_BOTTOM_PANEL, EP_NOTWIG_DEVICES, ExtensionConfig, ExtensionInfo,
    ExtensionPointDescriptor, ExtensionStatus, RemoteTarget, RuntimeRequest,
};

/// Browser host for WASM extension packages.
///
/// Loads packages with the platform WebAssembly API and mirrors the native
/// host's device factory and panel interfaces.
pub struct WebExtensionHost {
    loaded: Arc<WebLoadedExtensions>,
    runtime: WebRuntime,
    errors: Vec<String>,
}

impl WebExtensionHost {
    /// Loads browser extension packages. The browser build supports WASM
    /// entrypoints only, and disabled packages are reported without being
    /// instantiated.
    #[must_use]
    pub fn load(packages: Vec<WebExtensionPackage>, config: &ExtensionConfig) -> Self {
        let mut by_type = BTreeMap::new();
        let mut by_command = BTreeMap::new();
        let mut commands = BTreeMap::new();
        let mut audio_sub_editors = BTreeMap::new();
        let mut by_audio_sub_editor = BTreeMap::new();
        let mut bottom_panels = BTreeMap::new();
        let mut by_bottom_panel = BTreeMap::new();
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
        let mut errors = Vec::new();
        let calls = Arc::new(HostCallState::default());

        let mut by_id = BTreeMap::new();
        let mut by_implementation = BTreeMap::new();
        let mut by_command_target = BTreeMap::new();
        let mut by_audio_sub_editor_target = BTreeMap::new();
        let mut by_bottom_panel_target = BTreeMap::new();

        let mut pending = Vec::new();
        for package in packages {
            let installed_hash = config
                .settings
                .get(package.id())
                .and_then(|settings| settings.installed_hash.clone());
            if !config.is_enabled(package.id()) {
                pending.push(Some(PendingWebPackage::Disabled {
                    package,
                    installed_hash,
                }));
                continue;
            }
            let wasm = js_sys::Uint8Array::from(package.wasm.as_slice());
            match js_sys::WebAssembly::Module::new(&wasm) {
                Ok(module) => pending.push(Some(PendingWebPackage::Prepared {
                    package,
                    module,
                    installed_hash,
                })),
                Err(error) => pending.push(Some(PendingWebPackage::Failed {
                    package,
                    error: js_error(error),
                })),
            }
        }

        // Preload before any package enters the load phase.
        for slot in &mut pending {
            let Some(item) = slot.take() else {
                continue;
            };
            *slot = Some(match item {
                PendingWebPackage::Prepared {
                    package,
                    module,
                    installed_hash,
                } => match WebExtensionInstance::instantiate_preload_with_calls(
                    &module,
                    &package.manifest.id,
                    Arc::clone(&calls),
                ) {
                    Ok(_) => PendingWebPackage::Prepared {
                        package,
                        module,
                        installed_hash,
                    },
                    Err(error) => PendingWebPackage::Failed { package, error },
                },
                other => other,
            });
        }

        for item in pending.into_iter().flatten() {
            match item {
                PendingWebPackage::Disabled {
                    package,
                    installed_hash,
                } => infos.push(disabled_info(&package, installed_hash)),
                PendingWebPackage::Failed { package, error } => {
                    errors.push(format!("{}: {error}", package.id()));
                    infos.push(failed_info(&package, error, config));
                }
                PendingWebPackage::Prepared {
                    package,
                    module,
                    installed_hash,
                } => match load_package(package, module, installed_hash, Arc::clone(&calls)) {
                    Ok(extension) => {
                        let extension = Arc::new(extension);
                        by_id.insert(extension.manifest.id.clone(), Arc::clone(&extension));
                        for implementation in &extension.typed_implementations {
                            by_implementation
                                .insert(implementation.clone(), extension.manifest.id.clone());
                        }
                        by_command_target.extend(extension.command_targets.clone());
                        by_audio_sub_editor_target
                            .extend(extension.audio_sub_editor_targets.clone());
                        by_bottom_panel_target.extend(extension.bottom_panel_targets.clone());
                        infos.push(extension.info.clone());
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
                                    "duplicate browser extension command id"
                                );
                            } else {
                                commands.insert(command.id.clone(), command.clone());
                                by_command.insert(command.id.clone(), Arc::clone(&extension));
                            }
                        }
                        for point in &extension.points {
                            if points.contains_key(&point.id) {
                                tracing::warn!(
                                    point = %point.id,
                                    extension = %extension.manifest.id,
                                    "duplicate browser extension point id"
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
                                    "duplicate browser extension bottom panel id"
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
                                    "duplicate browser extension audio sub-editor id"
                                );
                            } else {
                                audio_sub_editors.insert(editor.id.clone(), editor.clone());
                                by_audio_sub_editor
                                    .insert(editor.id.clone(), Arc::clone(&extension));
                            }
                        }
                    }
                    Err((error, package)) => {
                        errors.push(format!("{}: {error}", package.id()));
                        infos.push(failed_info(&package, error, config));
                    }
                },
            }
        }

        let loaded = Arc::new(WebLoadedExtensions {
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
        let runtime = new_web_runtime(Arc::clone(&loaded), calls);
        Self {
            loaded,
            runtime,
            errors,
        }
    }

    /// Returns the status of every supplied package.
    #[must_use]
    pub fn infos(&self) -> &[ExtensionInfo] {
        &self.loaded.infos
    }

    /// Per-package failures collected while loading, in package order.
    #[must_use]
    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    /// Returns deduplicated device specs from loaded packages.
    #[must_use]
    pub fn specs(&self) -> Vec<DeviceSpec> {
        self.loaded.specs()
    }

    /// Returns resolved command descriptors in deterministic id order.
    #[must_use]
    pub fn commands(&self) -> Vec<CommandDescriptor> {
        self.loaded.commands()
    }

    /// Returns resolved audio-editor sub-editors from all loaded packages.
    #[must_use]
    pub fn audio_sub_editors(&self) -> Vec<AudioSubEditorDescriptor> {
        self.loaded.audio_sub_editors()
    }

    /// Returns resolved bottom-panel descriptors.
    #[must_use]
    pub fn bottom_panels(&self) -> Vec<notwig_ext_api::BottomPanelDescriptor> {
        self.loaded.bottom_panels()
    }

    /// Creates a host for extension-drawn bottom panels.
    #[must_use]
    pub fn bottom_panel_host(&self) -> Box<dyn BottomPanelHost> {
        Box::new(crate::web::bottom_panel::WebExtensionBottomPanelHost::new(
            Arc::clone(&self.loaded),
            Arc::clone(&self.runtime),
        ))
    }

    /// Returns extension points declared by loaded packages.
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
        let mut instance =
            WebExtensionInstance::instantiate(&extension.module, &extension.manifest.id)?;
        instance.execute_command(id, context)
    }

    /// Returns `true` when a loaded package provides `type_id`.
    #[must_use]
    pub fn has_type(&self, type_id: &str) -> bool {
        self.loaded.by_type.contains_key(type_id)
    }

    /// Creates a dynamic device factory for the loaded packages.
    #[must_use]
    pub fn factory(&self) -> Arc<dyn DeviceFactory> {
        Arc::new(WebExtensionDeviceFactory::new(Arc::clone(&self.loaded)))
    }

    /// Creates a panel host that keeps per-device UI state.
    #[must_use]
    pub fn panel_host(&self) -> Box<dyn DevicePanelHost> {
        Box::new(WebExtensionPanelHost::new(Arc::clone(&self.loaded)))
    }

    /// Creates a host that keeps per-clip extension sub-editor UI state.
    #[must_use]
    pub fn audio_sub_editor_host(&self) -> Box<dyn AudioSubEditorHost> {
        Box::new(WebExtensionAudioSubEditorHost::new(
            Arc::clone(&self.loaded),
            Arc::clone(&self.runtime),
        ))
    }
}

enum PendingWebPackage {
    Disabled {
        package: WebExtensionPackage,
        installed_hash: Option<String>,
    },
    Prepared {
        package: WebExtensionPackage,
        module: js_sys::WebAssembly::Module,
        installed_hash: Option<String>,
    },
    Failed {
        package: WebExtensionPackage,
        error: ExtensionError,
    },
}

#[allow(clippy::result_large_err)]
fn load_package(
    package: WebExtensionPackage,
    module: js_sys::WebAssembly::Module,
    installed_hash: Option<String>,
    calls: Arc<HostCallState>,
) -> Result<WebLoadedExtension, (ExtensionError, WebExtensionPackage)> {
    let mut instance = match WebExtensionInstance::instantiate_with_calls(
        &module,
        &package.manifest.id,
        Arc::clone(&calls),
    ) {
        Ok(instance) => instance,
        Err(error) => return Err((error, package)),
    };
    let registrations = match instance.registrations() {
        Ok(registrations) => registrations,
        Err(error) => return Err((error, package)),
    };
    if let Some(registrations) = &registrations
        && let Err(error) = contributions::validate_contracts(registrations)
    {
        return Err((error, package));
    }
    let typed_interfaces = registrations
        .as_ref()
        .map(|registrations| registrations.typed_interfaces.clone())
        .unwrap_or_default();
    let typed_implementations: Vec<String> = typed_interfaces
        .iter()
        .map(|typed| typed.implementation_id.clone())
        .collect();
    for typed in &typed_interfaces {
        calls.set_targets(
            typed.point.clone(),
            typed.hash,
            typed.abi_version,
            vec![RemoteTarget::new(typed.implementation_id.clone(), 1)],
        );
    }
    let resolved = match contributions::resolve(&package.manifest, registrations) {
        Ok(resolved) => resolved,
        Err(error) => return Err((error, package)),
    };
    let mut commands: BTreeMap<String, CommandDescriptor> = resolved
        .commands
        .into_iter()
        .map(|command| (command.id.clone(), command))
        .collect();
    let mut command_targets = BTreeMap::new();
    if let (Some(command_hash), Some(command_abi)) = (EP_COMMANDS.hash(), EP_COMMANDS.abi_version())
    {
        for typed in typed_interfaces
            .iter()
            .filter(|typed| typed.point == EP_COMMANDS.id())
        {
            let payload =
                match notwig_ext_api::bitcode::serialize(&CommandExtensionRequest::descriptor) {
                    Ok(payload) => payload,
                    Err(error) => {
                        return Err((
                            ExtensionError::Abi(format!(
                                "encode command descriptor request: {error}"
                            )),
                            package,
                        ));
                    }
                };
            let request = RuntimeRequest {
                target: RemoteTarget::new(typed.implementation_id.clone(), 1),
                trait_hash: command_hash,
                abi_version: command_abi,
                method: "descriptor".to_owned(),
                payload,
            };
            let payload = match instance.run_task(&request) {
                Ok(payload) => payload,
                Err(error) => return Err((error, package)),
            };
            let response: CommandExtensionResponse =
                match notwig_ext_api::bitcode::deserialize(&payload) {
                    Ok(response) => response,
                    Err(error) => {
                        return Err((
                            ExtensionError::Abi(format!(
                                "decode command descriptor response: {error}"
                            )),
                            package,
                        ));
                    }
                };
            let CommandExtensionResponse::descriptor(result) = response else {
                return Err((
                    ExtensionError::Abi("command descriptor response mismatch".into()),
                    package,
                ));
            };
            let mut descriptor = match result {
                Ok(descriptor) => descriptor,
                Err(error) => return Err((ExtensionError::Abi(error.to_string()), package)),
            };
            descriptor.extension_id = Some(package.manifest.id.clone());
            command_targets.insert(descriptor.id.clone(), typed.implementation_id.clone());
            commands.insert(descriptor.id.clone(), descriptor);
        }
    }
    let mut audio_sub_editors: BTreeMap<String, AudioSubEditorDescriptor> = resolved
        .audio_sub_editors
        .into_iter()
        .map(|editor| (editor.id.clone(), editor))
        .collect();
    let mut audio_sub_editor_targets = BTreeMap::new();
    if let (Some(hash), Some(abi)) = (
        EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.hash(),
        EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.abi_version(),
    ) {
        for typed in typed_interfaces
            .iter()
            .filter(|typed| typed.point == EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.id())
        {
            let payload = match notwig_ext_api::bitcode::serialize(
                &AudioSubEditorExtensionRequest::descriptor,
            ) {
                Ok(payload) => payload,
                Err(error) => {
                    return Err((
                        ExtensionError::Abi(format!(
                            "encode sub-editor descriptor request: {error}"
                        )),
                        package,
                    ));
                }
            };
            let request = RuntimeRequest {
                target: RemoteTarget::new(typed.implementation_id.clone(), 1),
                trait_hash: hash,
                abi_version: abi,
                method: "descriptor".to_owned(),
                payload,
            };
            let payload = match instance.run_task(&request) {
                Ok(payload) => payload,
                Err(error) => return Err((error, package)),
            };
            let response: AudioSubEditorExtensionResponse =
                match notwig_ext_api::bitcode::deserialize(&payload) {
                    Ok(response) => response,
                    Err(error) => {
                        return Err((
                            ExtensionError::Abi(format!(
                                "decode sub-editor descriptor response: {error}"
                            )),
                            package,
                        ));
                    }
                };
            let AudioSubEditorExtensionResponse::descriptor(result) = response else {
                return Err((
                    ExtensionError::Abi("sub-editor descriptor response mismatch".into()),
                    package,
                ));
            };
            let mut descriptor = match result {
                Ok(descriptor) => descriptor,
                Err(error) => return Err((ExtensionError::Abi(error.to_string()), package)),
            };
            descriptor.extension_id = Some(package.manifest.id.clone());
            audio_sub_editor_targets.insert(descriptor.id.clone(), typed.implementation_id.clone());
            audio_sub_editors.insert(descriptor.id.clone(), descriptor);
        }
    }
    let mut bottom_panels: BTreeMap<String, BottomPanelDescriptor> = resolved
        .bottom_panels
        .into_iter()
        .map(|panel| (panel.id.clone(), panel))
        .collect();
    let mut bottom_panel_targets = BTreeMap::new();
    if let (Some(hash), Some(abi)) = (
        EP_NOTWIG_BOTTOM_PANEL.hash(),
        EP_NOTWIG_BOTTOM_PANEL.abi_version(),
    ) {
        for typed in typed_interfaces
            .iter()
            .filter(|typed| typed.point == EP_NOTWIG_BOTTOM_PANEL.id())
        {
            let payload = match notwig_ext_api::bitcode::serialize(
                &BottomPanelExtensionRequest::descriptor,
            ) {
                Ok(payload) => payload,
                Err(error) => {
                    return Err((
                        ExtensionError::Abi(format!(
                            "encode bottom panel descriptor request: {error}"
                        )),
                        package,
                    ));
                }
            };
            let request = RuntimeRequest {
                target: RemoteTarget::new(typed.implementation_id.clone(), 1),
                trait_hash: hash,
                abi_version: abi,
                method: "descriptor".to_owned(),
                payload,
            };
            let payload = match instance.run_task(&request) {
                Ok(payload) => payload,
                Err(error) => return Err((error, package)),
            };
            let response: BottomPanelExtensionResponse =
                match notwig_ext_api::bitcode::deserialize(&payload) {
                    Ok(response) => response,
                    Err(error) => {
                        return Err((
                            ExtensionError::Abi(format!(
                                "decode bottom panel descriptor response: {error}"
                            )),
                            package,
                        ));
                    }
                };
            let BottomPanelExtensionResponse::descriptor(result) = response else {
                return Err((
                    ExtensionError::Abi("bottom panel descriptor response mismatch".into()),
                    package,
                ));
            };
            let mut descriptor = match result {
                Ok(descriptor) => descriptor,
                Err(error) => return Err((ExtensionError::Abi(error.to_string()), package)),
            };
            descriptor.extension_id = Some(package.manifest.id.clone());
            bottom_panel_targets.insert(descriptor.id.clone(), typed.implementation_id.clone());
            bottom_panels.insert(descriptor.id.clone(), descriptor);
        }
    }
    let mut specs = Vec::new();
    for device in &resolved.devices {
        let mut spec = match instance.describe(&device.type_id) {
            Ok(spec) => spec,
            Err(error) => return Err((error, package)),
        };
        if spec.type_id != device.type_id {
            return Err((
                ExtensionError::Manifest(format!(
                    "device type mismatch: registered {}, described {}",
                    device.type_id, spec.type_id
                )),
                package,
            ));
        }
        if matches!(spec.ui, DeviceUiSpec::Generic) {
            spec.ui = DeviceUiSpec::custom(format!("ext:{}", spec.type_id), None);
        }
        specs.push(spec);
    }
    let info = ExtensionInfo {
        id: package.manifest.id.clone(),
        name: package.manifest.name.clone(),
        vendor: package.manifest.vendor.clone(),
        version: package.manifest.version.clone(),
        description: package.manifest.description.clone(),
        image_path: None,
        capabilities: package.manifest.capabilities.clone(),
        status: ExtensionStatus::Loaded,
        enabled: true,
        device_count: specs.len(),
        targets: package
            .manifest
            .entrypoints
            .iter()
            .map(|entry| entry.target.clone())
            .collect(),
        installed_hash,
        error: None,
    };
    Ok(WebLoadedExtension {
        manifest: package.manifest,
        module,
        specs,
        commands: commands.into_values().collect(),
        audio_sub_editors: audio_sub_editors.into_values().collect(),
        bottom_panels: bottom_panels.into_values().collect(),
        points: resolved.points,
        typed_implementations,
        command_targets,
        audio_sub_editor_targets,
        bottom_panel_targets,
        info,
    })
}

fn disabled_info(package: &WebExtensionPackage, installed_hash: Option<String>) -> ExtensionInfo {
    ExtensionInfo {
        id: package.manifest.id.clone(),
        name: package.manifest.name.clone(),
        vendor: package.manifest.vendor.clone(),
        version: package.manifest.version.clone(),
        description: package.manifest.description.clone(),
        image_path: None,
        capabilities: package.manifest.capabilities.clone(),
        status: ExtensionStatus::Disabled,
        enabled: false,
        device_count: package.manifest.devices.len(),
        targets: package
            .manifest
            .entrypoints
            .iter()
            .map(|entry| entry.target.clone())
            .collect(),
        installed_hash,
        error: None,
    }
}

fn failed_info(
    package: &WebExtensionPackage,
    error: ExtensionError,
    config: &ExtensionConfig,
) -> ExtensionInfo {
    ExtensionInfo {
        id: package.manifest.id.clone(),
        name: package.manifest.name.clone(),
        vendor: package.manifest.vendor.clone(),
        version: package.manifest.version.clone(),
        description: package.manifest.description.clone(),
        image_path: None,
        capabilities: package.manifest.capabilities.clone(),
        status: ExtensionStatus::Failed,
        enabled: true,
        device_count: package.manifest.devices.len(),
        targets: package
            .manifest
            .entrypoints
            .iter()
            .map(|entry| entry.target.clone())
            .collect(),
        installed_hash: config
            .settings
            .get(package.id())
            .and_then(|settings| settings.installed_hash.clone()),
        error: Some(error.to_string()),
    }
}

fn js_error(value: wasm_bindgen::JsValue) -> ExtensionError {
    ExtensionError::Wasm(value.as_string().unwrap_or_else(|| format!("{value:?}")))
}
