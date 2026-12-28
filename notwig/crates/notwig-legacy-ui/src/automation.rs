//! Automatable parameter discovery for UI menus and lane labels.

use notwig_core::automation::{AutomationLane, AutomationTarget, TrackParam};
use notwig_core::dsp::ParamSpec;
use notwig_core::{
    AutomationLaneId, Curve, CurvePoint, DeviceChainId, ParamId, ParamValue, ProjectDoc, TrackId,
};

use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

/// One discoverable automation target.
#[derive(Debug, Clone)]
pub(crate) struct AutomationParameter {
    pub(crate) track_id: TrackId,
    pub(crate) target: AutomationTarget,
    pub(crate) name: String,
    pub(crate) spec: ParamSpec,
    pub(crate) bipolar: bool,
}

impl AutomationParameter {
    pub(crate) fn value_min(&self) -> f64 {
        self.spec.range.min
    }

    pub(crate) fn value_max(&self) -> f64 {
        self.spec.range.max
    }
}

impl NotwigUi {
    pub(crate) fn automation_parameters(
        &self,
        doc: &ProjectDoc,
        track_id: TrackId,
    ) -> Vec<AutomationParameter> {
        let Some(track) = doc.tracks.get(&track_id) else {
            return Vec::new();
        };
        let mut params = Vec::new();
        for (param, default, name, unit) in [
            (
                TrackParam::Volume,
                f64::from(track.mixer.volume_db.0),
                "Volume",
                notwig_core::dsp::Unit::Decibels,
            ),
            (
                TrackParam::Pan,
                f64::from(track.mixer.pan.0),
                "Pan",
                notwig_core::dsp::Unit::None,
            ),
            (
                TrackParam::Mute,
                if track.mixer.mute { 1.0 } else { 0.0 },
                "Mute",
                notwig_core::dsp::Unit::None,
            ),
            (
                TrackParam::Solo,
                if track.mixer.solo { 1.0 } else { 0.0 },
                "Solo",
                notwig_core::dsp::Unit::None,
            ),
        ] {
            let spec = match param {
                TrackParam::Volume => {
                    ParamSpec::continuous(ParamId::nil(), name, unit, -60.0, 6.0, default)
                }
                TrackParam::Pan => {
                    ParamSpec::continuous(ParamId::nil(), name, unit, -1.0, 1.0, default)
                }
                TrackParam::Mute | TrackParam::Solo => {
                    ParamSpec::boolean(ParamId::nil(), name, default >= 0.5)
                }
            };
            let bipolar = param == TrackParam::Pan;
            params.push(AutomationParameter {
                track_id,
                target: AutomationTarget::Track { track_id, param },
                name: name.to_owned(),
                spec,
                bipolar,
            });
        }

        let mut devices = Vec::new();
        collect_chain_devices(doc, track.main_chain, &mut devices);
        for device_id in devices {
            let Some(device) = doc.devices.get(&device_id) else {
                continue;
            };
            let Some(spec) = self.registry.resolve(&device.type_id, device.version) else {
                continue;
            };
            let device_name = device.name.clone().unwrap_or_else(|| spec.name.clone());
            for param in &spec.params {
                if !param.flags.visible || !param.flags.automatable {
                    continue;
                }
                let bipolar = param.range.min < 0.0 && param.range.max > 0.0;
                params.push(AutomationParameter {
                    track_id,
                    target: AutomationTarget::Device {
                        device_id,
                        param_id: param.id,
                    },
                    name: format!("{device_name}: {}", param.name),
                    spec: param.clone(),
                    bipolar,
                });
            }
        }
        params
    }

    pub(crate) fn automation_parameter(
        &self,
        doc: &ProjectDoc,
        track_id: TrackId,
        target: AutomationTarget,
    ) -> Option<AutomationParameter> {
        match target {
            AutomationTarget::Track {
                track_id: owner,
                param,
            } => {
                let track = doc.tracks.get(&owner)?;
                Some(track_parameter(owner, track, param))
            }
            AutomationTarget::Device {
                device_id,
                param_id,
            } => {
                let device = doc.devices.get(&device_id)?;
                let spec = self.registry.resolve(&device.type_id, device.version)?;
                let param = spec.params.iter().find(|param| param.id == param_id)?;
                if !param.flags.visible || !param.flags.automatable {
                    return None;
                }
                let device_name = device.name.clone().unwrap_or_else(|| spec.name.clone());
                Some(AutomationParameter {
                    track_id,
                    target,
                    name: format!("{device_name}: {}", param.name),
                    spec: param.clone(),
                    bipolar: param.range.min < 0.0 && param.range.max > 0.0,
                })
            }
        }
    }

    pub(crate) fn automation_current_value(doc: &ProjectDoc, param: &AutomationParameter) -> f64 {
        match param.target {
            AutomationTarget::Track {
                track_id,
                param: track_param,
            } => doc
                .tracks
                .get(&track_id)
                .map_or(param_default(&param.spec), |track| match track_param {
                    TrackParam::Volume => f64::from(track.mixer.volume_db.0),
                    TrackParam::Pan => f64::from(track.mixer.pan.0),
                    TrackParam::Mute => f64::from(u8::from(track.mixer.mute)),
                    TrackParam::Solo => f64::from(u8::from(track.mixer.solo)),
                }),
            AutomationTarget::Device {
                device_id,
                param_id,
            } => doc
                .devices
                .get(&device_id)
                .and_then(|device| device.param_values.get(&param_id))
                .map_or(param_default(&param.spec), |value| {
                    param.spec.physical(value)
                }),
        }
    }

    pub(crate) fn start_automation(
        &mut self,
        doc: &ProjectDoc,
        param: &AutomationParameter,
        runtime: &RuntimeView,
    ) {
        if let Some(lane) = doc.automation.find(param.track_id, param.target) {
            self.automation_visible_tracks.insert(param.track_id);
            self.open_automation_editor(lane.id, lane.curve.clone());
            return;
        }
        let (start, end) = self.state.selection.time.as_ref().map_or_else(
            || {
                let start = runtime.play_start;
                let bar = doc.meta.bar_length();
                (start, start + bar + bar + bar + bar)
            },
            |selection| (selection.range.start, selection.range.end),
        );
        let value =
            Self::automation_current_value(doc, param).clamp(param.value_min(), param.value_max());
        let curve =
            Curve::from_points([CurvePoint::new(start, value), CurvePoint::new(end, value)])
                .unwrap_or_default();
        let lane = AutomationLane {
            id: AutomationLaneId::from_uuid(uuid::Uuid::new_v4()),
            track_id: param.track_id,
            target: param.target,
            value_min: param.value_min(),
            value_max: param.value_max(),
            bipolar: param.bipolar,
            curve: curve.clone(),
        };
        self.automation_visible_tracks.insert(param.track_id);
        self.open_automation_editor(lane.id, curve);
        self.emit(UiIntent::CreateAutomationLane { lane });
    }

    pub(crate) fn automation_parameter_menu(
        &mut self,
        ui: &mut egui::Ui,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
        param: &AutomationParameter,
    ) {
        if ui.button("Show automation").clicked() {
            self.start_automation(doc, param, runtime);
            ui.close();
        }
    }
}

fn track_parameter(
    track_id: TrackId,
    track: &notwig_core::Track,
    param: TrackParam,
) -> AutomationParameter {
    let (default, name, unit) = match param {
        TrackParam::Volume => (
            f64::from(track.mixer.volume_db.0),
            "Volume",
            notwig_core::dsp::Unit::Decibels,
        ),
        TrackParam::Pan => (
            f64::from(track.mixer.pan.0),
            "Pan",
            notwig_core::dsp::Unit::None,
        ),
        TrackParam::Mute => (
            if track.mixer.mute { 1.0 } else { 0.0 },
            "Mute",
            notwig_core::dsp::Unit::None,
        ),
        TrackParam::Solo => (
            if track.mixer.solo { 1.0 } else { 0.0 },
            "Solo",
            notwig_core::dsp::Unit::None,
        ),
    };
    let spec = match param {
        TrackParam::Volume => {
            ParamSpec::continuous(ParamId::nil(), name, unit, -60.0, 6.0, default)
        }
        TrackParam::Pan => ParamSpec::continuous(ParamId::nil(), name, unit, -1.0, 1.0, default),
        TrackParam::Mute | TrackParam::Solo => {
            ParamSpec::boolean(ParamId::nil(), name, default >= 0.5)
        }
    };
    AutomationParameter {
        track_id,
        target: AutomationTarget::Track { track_id, param },
        name: name.to_owned(),
        spec,
        bipolar: param == TrackParam::Pan,
    }
}

fn param_default(spec: &ParamSpec) -> f64 {
    match &spec.default {
        ParamValue::F64(value) => *value,
        ParamValue::I64(value) => *value as f64,
        ParamValue::Bool(value) => f64::from(u8::from(*value)),
        ParamValue::EnumIndex(value) => f64::from(*value),
    }
}

fn collect_chain_devices(
    doc: &ProjectDoc,
    chain: DeviceChainId,
    out: &mut Vec<notwig_core::DeviceId>,
) {
    let Some(chain) = doc.chains.get(&chain) else {
        return;
    };
    let mut stack = chain.devices.clone();
    while let Some(device_id) = stack.pop() {
        out.push(device_id);
        if let Some(device) = doc.devices.get(&device_id) {
            for child in &device.child_chains {
                if let Some(chain) = doc.chains.get(child) {
                    stack.extend(chain.devices.iter().rev().copied());
                }
            }
        }
    }
}
