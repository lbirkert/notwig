use std::collections::BTreeMap;

use egui::{Color32, Vec2};
use notwig_core::dsp::{DeviceSpec, ParamKind};
use notwig_core::{DeviceInstance, Norm01, ParamValue};
use notwig_ext_core::device_panel::context::{
    DeviceDrawContext, DeviceMeterSnapshot, ThemeSnapshot,
};
use notwig_ext_core::device_panel::geometry::Color;
use notwig_ext_core::device_panel::panel::PanelAction;
use notwig_ext_core::device_panel::panel_frame::PanelInput;

use super::panel_render::{paint_panel_frame, panel_input, to_cursor};
use crate::shell::AppUiState;
use crate::shell::theme;

impl AppUiState {
    /// Paints a device-owned panel inside a builder guest-leaf rectangle.
    pub(crate) fn device_panel_leaf(
        &mut self,
        ctx: &egui::Context,
        doc: &notwig_core::ProjectDoc,
        runtime: &crate::shell::runtime::RuntimeView,
        device_id: notwig_core::DeviceId,
        rect: egui::Rect,
    ) {
        let Some(device) = doc.devices.get(&device_id).cloned() else {
            return;
        };
        let Some(spec) = self.registry.resolve_latest(&device.type_id).cloned() else {
            return;
        };
        let painter = ctx
            .layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new(("device-panel-leaf", device_id)),
            ))
            .with_clip_rect(rect);
        let focused = ctx
            .input(|input| input.pointer.hover_pos())
            .is_some_and(|pos| rect.contains(pos));
        let meter = runtime
            .device_meters
            .get(&device_id)
            .copied()
            .unwrap_or_default();
        self.draw_extension_device_panel(
            ctx,
            &painter,
            &device,
            &spec,
            doc.meta.sample_rate.value(),
            meter,
            rect,
            focused,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_extension_device_panel(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        device: &DeviceInstance,
        spec: &DeviceSpec,
        sample_rate: u32,
        meter: DeviceMeterSnapshot,
        target: egui::Rect,
        focused: bool,
    ) -> bool {
        let selected = self.state.selection.devices.contains(&device.id);
        let size = target.size();
        let panel_input = panel_input(ctx, target, size, focused);
        let context = device_context(
            device,
            spec,
            sample_rate,
            selected,
            meter,
            panel_input,
            size,
        );
        let key = device.id.to_string();
        let frame = if let Some(host) = self.device_panel_host.as_mut() {
            host.draw_device_panel(&device.type_id, &context)
        } else {
            None
        };
        let frame = match frame {
            Some(frame) if frame.validate().is_ok() => {
                self.last_extension_frames
                    .insert(key.clone(), frame.clone());
                Some(frame)
            }
            _ => self.last_extension_frames.get(&key).cloned(),
        };
        let Some(frame) = frame else {
            paint_panel_placeholder(painter, target);
            return false;
        };
        paint_panel_frame(self, ctx, painter, device, spec, &frame, target);
        if frame.wants_keyboard && focused {
            self.extension_panel_keyboard = true;
        }
        true
    }

    pub(super) fn apply_panel_actions(
        &mut self,
        ctx: &egui::Context,
        device: &DeviceInstance,
        spec: &DeviceSpec,
        actions: &[PanelAction],
    ) {
        for action in actions {
            match action {
                PanelAction::SetParamNormalized { param_id, norm } => {
                    let Ok(id) = param_id.parse::<notwig_core::ParamId>() else {
                        continue;
                    };
                    let Some(param) = spec.params.iter().find(|param| param.id == id) else {
                        continue;
                    };
                    self.emit(crate::shell::intent::UiIntent::SetParam {
                        device_id: device.id,
                        param_id: id,
                        value: param.value_from_norm(Norm01::clamped(*norm)),
                    });
                }
                PanelAction::SetParamValue { param_id, value } => {
                    let Ok(id) = param_id.parse::<notwig_core::ParamId>() else {
                        continue;
                    };
                    let Some(param) = spec.params.iter().find(|param| param.id == id) else {
                        continue;
                    };
                    let Some(value) =
                        validated_param_value(param, &notwig_core::ParamValue::F64(*value))
                    else {
                        continue;
                    };
                    self.emit(crate::shell::intent::UiIntent::SetParam {
                        device_id: device.id,
                        param_id: id,
                        value,
                    });
                }
                PanelAction::SetCursor { cursor } => {
                    ctx.set_cursor_icon(to_cursor(*cursor));
                }
                PanelAction::RequestRepaint => ctx.request_repaint(),
            }
        }
    }
}

fn device_context(
    device: &DeviceInstance,
    spec: &DeviceSpec,
    sample_rate: u32,
    selected: bool,
    meter: DeviceMeterSnapshot,
    input: PanelInput,
    size: Vec2,
) -> DeviceDrawContext {
    DeviceDrawContext {
        device_id: device.id.to_string(),
        type_id: device.type_id.clone(),
        name: device.name.clone().unwrap_or_else(|| spec.name.clone()),
        sample_rate,
        width: size.x,
        height: size.y,
        selected,
        bypassed: device.bypass,
        params: device
            .param_values
            .iter()
            .map(|(id, value)| (*id, value.clone()))
            .collect::<BTreeMap<_, _>>(),
        theme: theme_snapshot(),
        input,
        meter,
    }
}

pub(crate) fn theme_snapshot() -> ThemeSnapshot {
    ThemeSnapshot {
        accent: to_color32(theme::ACCENT),
        accent_dim: to_color32(theme::ACCENT_DIM),
        playhead: to_color32(theme::PLAYHEAD),
        panel: to_color32(theme::PANEL),
        panel_light: to_color32(theme::PANEL_LIGHT),
        lane: to_color32(theme::LANE),
        grid: to_color32(theme::GRID),
        grid_strong: to_color32(theme::GRID_STRONG),
        text: Color::rgb(235, 237, 242),
        text_muted: to_color32(theme::TEXT_MUTED),
        selection: to_color32(theme::SELECTION),
        clip_audio: to_color32(theme::CLIP_AUDIO),
        clip_midi: to_color32(theme::CLIP_MIDI),
    }
}

fn validated_param_value(
    param: &notwig_core::dsp::ParamSpec,
    value: &ParamValue,
) -> Option<ParamValue> {
    match param.kind {
        ParamKind::Bool => match value {
            ParamValue::Bool(value) => Some(ParamValue::Bool(*value)),
            _ => None,
        },
        ParamKind::Enum => match value {
            ParamValue::EnumIndex(value) => {
                Some(ParamValue::EnumIndex((*value).min(param.range.max as u32)))
            }
            _ => None,
        },
        ParamKind::Continuous | ParamKind::Discrete => {
            let raw = match value {
                ParamValue::F64(value) => *value,
                ParamValue::I64(value) => *value as f64,
                _ => return None,
            };
            if !raw.is_finite() {
                return None;
            }
            let clamped = param.range.clamp(raw);
            let stepped = if let Some(step) = param.range.step.filter(|step| *step > 0.0) {
                let steps = ((clamped - param.range.min) / step).round();
                (param.range.min + steps * step).clamp(param.range.min, param.range.max)
            } else {
                clamped
            };
            Some(ParamValue::F64(stepped))
        }
    }
}

fn to_color32(color: Color32) -> Color {
    let [r, g, b, a] = color.to_array();
    Color::rgba(r, g, b, a)
}

fn paint_panel_placeholder(painter: &egui::Painter, target: egui::Rect) {
    let target = target.intersect(painter.clip_rect());
    painter.with_clip_rect(target).text(
        target.center(),
        egui::Align2::CENTER_CENTER,
        "Extension panel unavailable",
        egui::FontId::proportional(11.0),
        crate::shell::theme::TEXT_MUTED,
    );
}
