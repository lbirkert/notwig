//! Shared runtime contribution resolution for native and browser hosts.

use std::collections::{BTreeMap, BTreeSet};

use notwig_core::dsp::DeviceSpec;
use notwig_ext_api::{
    ABI_VERSION, AudioSubEditorDescriptor, BottomPanelDescriptor, CommandDescriptor,
    DeviceRegistrationDescriptor, EP_COMMANDS, EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR,
    EP_NOTWIG_BOTTOM_PANEL, EP_NOTWIG_DEVICES, ExtensionManifest, ExtensionPointDescriptor,
    ExtensionRegistrations, MAX_COMMAND_DESCRIPTION_BYTES, REGISTRATION_MANIFEST_VERSION,
    validate_when,
};

use crate::error::ExtensionError;

pub(crate) struct ResolvedContributions {
    pub(crate) points: Vec<ExtensionPointDescriptor>,
    pub(crate) devices: Vec<DeviceRegistrationDescriptor>,
    pub(crate) commands: Vec<CommandDescriptor>,
    pub(crate) audio_sub_editors: Vec<AudioSubEditorDescriptor>,
    pub(crate) bottom_panels: Vec<BottomPanelDescriptor>,
}

pub(crate) fn resolve(
    manifest: &ExtensionManifest,
    runtime: Option<ExtensionRegistrations>,
) -> Result<ResolvedContributions, ExtensionError> {
    let runtime = runtime.unwrap_or_default();
    if runtime.version != REGISTRATION_MANIFEST_VERSION {
        return Err(ExtensionError::Abi(format!(
            "unsupported registration manifest version {}",
            runtime.version
        )));
    }

    let mut devices: BTreeMap<String, DeviceRegistrationDescriptor> = manifest
        .devices
        .iter()
        .map(|declaration| {
            (
                declaration.type_id.clone(),
                DeviceRegistrationDescriptor {
                    point: EP_NOTWIG_DEVICES.id().to_owned(),
                    type_id: declaration.type_id.clone(),
                },
            )
        })
        .collect();

    for device in runtime.devices {
        if device.point != EP_NOTWIG_DEVICES.id() {
            return Err(ExtensionError::Abi(format!(
                "device {} registered on unsupported point {}",
                device.type_id, device.point
            )));
        }
        devices.insert(device.type_id.clone(), device);
    }

    let mut commands: BTreeMap<String, CommandDescriptor> = manifest
        .command_contributions()
        .map(|contribution| {
            (
                contribution.id.clone(),
                CommandDescriptor {
                    id: contribution.id.clone(),
                    title: contribution.title.clone().unwrap_or_default(),
                    category: contribution.category.clone().unwrap_or_default(),
                    description: contribution.description.clone().unwrap_or_default(),
                    when: contribution.when.clone(),
                    default_bindings: contribution.default_bindings.clone(),
                    extension_id: Some(manifest.id.clone()),
                },
            )
        })
        .collect();

    for mut command in runtime.commands {
        command.extension_id = Some(manifest.id.clone());
        if let Some(manifest_command) = commands.get(&command.id) {
            merge_command(&mut command, manifest_command);
        }
        validate_command(&command)?;
        commands.insert(command.id.clone(), command);
    }

    let mut audio_sub_editors: BTreeMap<String, AudioSubEditorDescriptor> = manifest
        .audio_sub_editor_contributions()
        .map(|contribution| {
            (
                contribution.id.clone(),
                AudioSubEditorDescriptor {
                    id: contribution.id.clone(),
                    title: contribution.title.clone().unwrap_or_default(),
                    category: contribution.category.clone().unwrap_or_default(),
                    order: contribution.order,
                    extension_id: Some(manifest.id.clone()),
                },
            )
        })
        .collect();

    for mut editor in runtime.audio_sub_editors {
        editor.extension_id = Some(manifest.id.clone());
        if let Some(manifest_editor) = audio_sub_editors.get(&editor.id) {
            merge_audio_sub_editor(&mut editor, manifest_editor);
        }
        audio_sub_editors.insert(editor.id.clone(), editor);
    }

    Ok(ResolvedContributions {
        points: runtime.points,
        devices: devices.into_values().collect(),
        commands: commands.into_values().collect(),
        audio_sub_editors: audio_sub_editors.into_values().collect(),
        bottom_panels: runtime
            .bottom_panels
            .into_iter()
            .map(|mut panel| {
                panel.extension_id = Some(manifest.id.clone());
                panel
            })
            .collect(),
    })
}

#[allow(dead_code)]
pub(crate) fn validate_contracts(
    registrations: &ExtensionRegistrations,
) -> Result<(), ExtensionError> {
    for point in &registrations.points {
        match (point.hash, point.abi_version) {
            (Some(hash), Some(abi)) => {
                if abi != ABI_VERSION {
                    return Err(ExtensionError::Abi(format!(
                        "point `{}` declares ABI {abi}, host requires {ABI_VERSION}",
                        point.id
                    )));
                }
                if let Some((expected_hash, expected_abi)) = builtin_contract(&point.id)
                    && (hash != expected_hash || abi != expected_abi)
                {
                    return Err(ExtensionError::Abi(format!(
                        "point `{}` contract {:016x}/{abi} does not match host {:016x}/{expected_abi}",
                        point.id, hash, expected_hash
                    )));
                }
            }
            (None, None) => {}
            _ => {
                return Err(ExtensionError::Abi(format!(
                    "point `{}` declares a partial hash/ABI contract",
                    point.id
                )));
            }
        }
    }
    for typed in &registrations.typed_interfaces {
        if typed.abi_version != ABI_VERSION {
            return Err(ExtensionError::Abi(format!(
                "implementation `{}` declares ABI {}, host requires {ABI_VERSION}",
                typed.implementation_id, typed.abi_version
            )));
        }
        if let Some(point) = registrations
            .points
            .iter()
            .find(|point| point.id == typed.point)
            && (point.hash != Some(typed.hash) || point.abi_version != Some(typed.abi_version))
        {
            return Err(ExtensionError::Abi(format!(
                "implementation `{}` contract does not match point `{}`",
                typed.implementation_id, typed.point
            )));
        }
        if let Some((expected_hash, expected_abi)) = builtin_contract(&typed.point)
            && (typed.hash != expected_hash || typed.abi_version != expected_abi)
        {
            return Err(ExtensionError::Abi(format!(
                "implementation `{}` contract does not match host point `{}`",
                typed.implementation_id, typed.point
            )));
        }
    }
    Ok(())
}

#[allow(dead_code)]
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

pub(crate) fn deduplicated_specs<'a>(
    specs: impl IntoIterator<Item = &'a DeviceSpec>,
) -> Vec<DeviceSpec> {
    let mut seen = BTreeSet::new();
    specs
        .into_iter()
        .filter(|spec| seen.insert(spec.type_id.as_str()))
        .cloned()
        .collect()
}

pub(crate) fn sort_audio_sub_editors(editors: &mut [AudioSubEditorDescriptor]) {
    editors.sort_by(|a, b| {
        a.category
            .cmp(&b.category)
            .then_with(|| a.order.cmp(&b.order))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.id.cmp(&b.id))
    });
}

fn merge_command(runtime: &mut CommandDescriptor, manifest: &CommandDescriptor) {
    if runtime.title.is_empty() {
        runtime.title.clone_from(&manifest.title);
    }
    if runtime.category.is_empty() {
        runtime.category.clone_from(&manifest.category);
    }
    if runtime.description.is_empty() {
        runtime.description.clone_from(&manifest.description);
    }
    if runtime.when.is_none() {
        runtime.when.clone_from(&manifest.when);
    }
    if runtime.default_bindings.is_empty() {
        runtime
            .default_bindings
            .clone_from(&manifest.default_bindings);
    }
}

fn merge_audio_sub_editor(
    runtime: &mut AudioSubEditorDescriptor,
    manifest: &AudioSubEditorDescriptor,
) {
    if runtime.title.is_empty() {
        runtime.title.clone_from(&manifest.title);
    }
    if runtime.category.is_empty() {
        runtime.category.clone_from(&manifest.category);
    }
    if runtime.order == 0 {
        runtime.order = manifest.order;
    }
}

fn validate_command(command: &CommandDescriptor) -> Result<(), ExtensionError> {
    if command.title.trim().is_empty() || command.category.trim().is_empty() {
        return Err(ExtensionError::Abi(format!(
            "command {} must declare a title and category",
            command.id
        )));
    }
    if command.description.len() > MAX_COMMAND_DESCRIPTION_BYTES {
        return Err(ExtensionError::Abi(format!(
            "command {} description is too long",
            command.id
        )));
    }
    if let Some(when) = &command.when {
        validate_when(when).map_err(|error| {
            ExtensionError::Abi(format!("command {} has invalid when: {error}", command.id))
        })?;
    }
    Ok(())
}
