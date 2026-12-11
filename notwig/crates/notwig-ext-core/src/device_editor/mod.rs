//! Device editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::shell::intent::UiIntent;
use crate::state::OpenedEditor;
use crate::state::ui_state::CoreUiState;
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ParamValue;
use notwig_core::dsp::ParamKind;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar_ui::UiBuilder;
pub const DEVICE_PANEL_LEAF_PREFIX: &str = "notwig.core.device_panel:";

use crate::PACK;

use teilbar::prelude::*;

/// Draws the device editor.
#[teilbar_ext_trait]
pub trait DeviceEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the device editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DeviceEditor, count = 1)]
pub struct DeviceEditorEp;

/// Core implementation: draws the device editor directly with
/// the application state fetched through `AppStateEp`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceEditor;

impl DeviceEditor for CoreDeviceEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut app_data = cx.extension(crate::AppStateEp).get().await?;
        let host = cx
            .state::<crate::HostUiContext>()
            .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
        let result = host
            .with_frame(|frame| -> Result<_, crate::ExtensionError> {
                let mut state = crate::state::CoreUiState {
                    ui: &mut app_data,
                    doc: &frame.doc,
                    runtime: &frame.runtime,
                    ctx: &frame.ctx,
                };
                Ok(self.draw_region(&mut state, ui))
            })
            .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??;
        cx.extension(crate::AppStateEp).set(app_data).await?;
        Ok(result)
    }
}

/// Registers the device editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceEditorEp);
    pack.adds(DeviceEditorEp, || CoreDeviceEditor);
}

pub(crate) mod browser;
pub(crate) mod renderer;

pub(crate) use browser::DeviceBrowserState;

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreDeviceEditor {
    pub(crate) fn draw_region(&self, state: &mut CoreUiState<'_>, mut ui: UiBuilder) -> UiBuilder {
        if state.ui.currently_opened != Some(OpenedEditor::DeviceEditor) {
            return ui;
        }
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        let mut panel = ui.stack(Padding::ZERO);
        panel.set_surface(notwig_ui::SurfaceStyle {
            fill: Some(UiColor::rgb(0, 0, 0)),
            ..Default::default()
        });
        panel.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            UiColor::rgb(0, 0, 0),
            0.0,
        );
        let mut column = panel.column(6.0, Padding::symmetric(6.0, 4.0));
        column.label_with_style(
            "Device Editor",
            UiTextStyle {
                font: UiFont::proportional(15.0),
                color: theme.text,
            },
        );

        let device_id = state.ui.state.selection.primary_device();
        let device = device_id.and_then(|id| state.doc.devices.get(&id).cloned());
        let track = state
            .ui
            .state
            .selection
            .primary_track()
            .and_then(|id| state.doc.tracks.get(&id).cloned());

        if let Some(device) = &device {
            column.label_with_style(
                format!(
                    "{} · {}",
                    device
                        .name
                        .clone()
                        .unwrap_or_else(|| device.type_id.clone()),
                    device.type_id
                ),
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text_muted,
                },
            );
            ui_scope!(column.row(8.0, Padding::ZERO), {
                let mut bypass = device.bypass;
                if notwig_ui::widgets::checkbox(column, "device.bypass", "Bypass", &mut bypass)
                    .pressed()
                {
                    state.ui.emit(UiIntent::SetDeviceBypass {
                        device_id: device.id,
                        bypass,
                    });
                }
                let mut active = device.active;
                if notwig_ui::widgets::checkbox(column, "device.active", "Active", &mut active)
                    .pressed()
                {
                    state.ui.emit(UiIntent::SetDevicesActive {
                        device_ids: vec![device.id],
                        active,
                    });
                }
            });
            if state
                .runtime
                .plugins
                .iter()
                .any(|plugin| plugin.type_id == device.type_id)
            {
                ui_scope!(column.row(8.0, Padding::ZERO), {
                    if column
                        .button_with_id("device.open-plugin", "Open plugin window")
                        .pressed()
                    {
                        state.ui.emit(UiIntent::OpenPluginWindow {
                            device_id: device.id,
                        });
                    }
                    column.label_with_style(
                        "Plugin",
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text_muted,
                        },
                    );
                });
            }
            if let Some(track) = &track
                && let Some(chain) = state.doc.chains.get(&track.main_chain)
            {
                let mut row = column.row(4.0, Padding::ZERO);
                let mut cards = Vec::with_capacity(chain.devices.len());
                for (index, id) in chain.devices.iter().enumerate() {
                    let Some(item) = state.doc.devices.get(id) else {
                        continue;
                    };
                    let name = item.name.clone().unwrap_or_else(|| item.type_id.clone());
                    let response = row.button_with_id(format!("device.chain.{id}"), name);
                    if response.pressed() {
                        state.ui.emit(UiIntent::SelectDevice(*id));
                    }
                    cards.push((*id, response.rect));
                    if row
                        .button_with_id(format!("device.chain.insert.{}", index + 1), "+")
                        .pressed()
                    {
                        state
                            .ui
                            .open_device_browser(track.id, track.main_chain, index + 1);
                    }
                }
                if row.button_with_id("device.chain.insert.end", "+").pressed() {
                    state
                        .ui
                        .open_device_browser(track.id, track.main_chain, chain.devices.len());
                }
                column.add(row);

                let pointer = state.ctx.input(|input| input.pointer.interact_pos());
                let pressed = state.ctx.input(|input| input.pointer.primary_pressed());
                let released = state.ctx.input(|input| input.pointer.primary_released());
                let down = state.ctx.input(|input| input.pointer.any_down());
                if pressed
                    && let Some(pointer) = pointer
                    && let Some((drag_id, _)) =
                        cards.iter().find(|(_, rect)| rect.contains(pointer))
                    && let Some(origin) = chain.devices.iter().position(|id| id == drag_id)
                {
                    state.ui.device_drag = Some(crate::state::DeviceDragState {
                        device_id: *drag_id,
                        chain_id: track.main_chain,
                        origin,
                        target: origin,
                        cards: cards.clone(),
                    });
                }
                if let Some(mut drag) = state.ui.device_drag.take() {
                    if down && let Some(pointer) = pointer {
                        let mut target = 0;
                        for (index, (_, rect)) in drag.cards.iter().enumerate() {
                            if pointer.x > rect.center().x {
                                target = index + 1;
                            }
                        }
                        drag.target = target;
                    }
                    let target_x = drag
                        .cards
                        .get(drag.target)
                        .map(|(_, rect)| rect.left())
                        .or_else(|| drag.cards.last().map(|(_, rect)| rect.right()))
                        .unwrap_or(0.0);
                    let line = drag.cards.first().map_or(
                        Rect::from_min_size(Pos2::new(target_x, 0.0), vec2(2.0, 24.0)),
                        |(_, rect)| {
                            Rect::from_min_size(
                                Pos2::new(target_x - 1.0, rect.top()),
                                vec2(2.0, rect.height()),
                            )
                        },
                    );
                    column.paint_rect_at(Pos2::ZERO, line, Some(theme.accent), None, 1.0);
                    if released {
                        let mut insert = drag.target;
                        if drag.target > drag.origin {
                            insert = insert.saturating_sub(1);
                        }
                        insert = insert.min(chain.devices.len().saturating_sub(1));
                        if insert != drag.origin {
                            state.ui.emit(UiIntent::MoveDevice {
                                device_id: drag.device_id,
                                to_chain: drag.chain_id,
                                index: insert,
                            });
                        }
                    } else {
                        state.ui.device_drag = Some(drag);
                    }
                }
                if let Some(index) = chain.devices.iter().position(|id| *id == device.id) {
                    ui_scope!(column.row(4.0, Padding::ZERO), {
                        if index > 0
                            && column
                                .button_with_id("device.chain.move-left", "◀")
                                .pressed()
                        {
                            state.ui.emit(UiIntent::MoveDevice {
                                device_id: device.id,
                                to_chain: track.main_chain,
                                index: index - 1,
                            });
                        }
                        if index + 1 < chain.devices.len()
                            && column
                                .button_with_id("device.chain.move-right", "▶")
                                .pressed()
                        {
                            state.ui.emit(UiIntent::MoveDevice {
                                device_id: device.id,
                                to_chain: track.main_chain,
                                index: index + 1,
                            });
                        }
                    });
                }
            }

            let spec = state.ui.registry.resolve_latest(&device.type_id).cloned();
            let is_plugin = state
                .runtime
                .plugins
                .iter()
                .any(|plugin| plugin.type_id == device.type_id);
            let extension_panel = matches!(
                crate::device_editor::renderer::device_renderer(spec.as_ref()),
                crate::device_editor::renderer::DeviceRendererKind::Extension(_)
            );
            if device.type_id == notwig_core::dsp::stock::EQ_TYPE_ID {
                let size = vec2(300.0, 70.0);
                let mut eq = column.stack(Padding::ZERO);
                eq.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
                eq.paint_line(
                    vec![
                        Pos2::new(0.0, size.y * 0.5),
                        Pos2::new(size.x, size.y * 0.5),
                    ],
                    theme.grid,
                    1.0,
                    size,
                );
                let sample_rate = f64::from(state.doc.meta.sample_rate.0.max(1));
                let param_values = device
                    .param_values
                    .iter()
                    .map(|(id, value)| (*id, value.clone()))
                    .collect::<std::collections::BTreeMap<_, _>>();
                let points = (0..=64)
                    .map(|index| {
                        let t = index as f32 / 64.0;
                        let frequency = 20.0 * (20_000.0_f64 / 20.0).powf(f64::from(t));
                        let magnitude = notwig_core::dsp::eq_magnitude_response(
                            &param_values,
                            sample_rate,
                            frequency,
                        );
                        let db = 20.0 * magnitude.max(1e-9).log10();
                        let y = size.y * 0.5 - (db / 24.0) as f32 * size.y * 0.5;
                        Pos2::new(t * size.x, y.clamp(0.0, size.y))
                    })
                    .collect();
                eq.paint_line(points, theme.accent, 1.5, size);
                let value_of = |band: usize, offset| {
                    device
                        .param_values
                        .get(&notwig_core::dsp::stock::band_param(band, offset))
                        .and_then(ParamValue::as_f64)
                        .unwrap_or(0.0)
                };
                for band in 0..4 {
                    let enabled = matches!(
                        device
                            .param_values
                            .get(&notwig_core::dsp::stock::band_param(band, 0)),
                        Some(ParamValue::Bool(true))
                    );
                    if !enabled {
                        continue;
                    }
                    let frequency = value_of(band, 2).clamp(20.0, 20_000.0);
                    let gain = value_of(band, 3).clamp(-24.0, 24.0);
                    let t = (frequency / 20.0).ln() / (20_000.0_f64 / 20.0).ln();
                    let x = (t as f32 * size.x).clamp(5.0, size.x - 5.0);
                    let y = (size.y * 0.5 - (gain / 24.0) as f32 * size.y * 0.5)
                        .clamp(5.0, size.y - 5.0);
                    let handle_rect = Rect::from_center_size(Pos2::new(x, y), vec2(10.0, 10.0));
                    let selected =
                        state
                            .ui
                            .last_touched_param
                            .get(&device.id)
                            .is_some_and(|param| {
                                *param == notwig_core::dsp::stock::band_param(band, 2)
                                    || *param == notwig_core::dsp::stock::band_param(band, 3)
                            });
                    let mut handle = eq.child_at(handle_rect);
                    handle.paint_circle(
                        Pos2::new(5.0, 5.0),
                        4.5,
                        Some(if selected {
                            theme.selection
                        } else {
                            theme.accent
                        }),
                        Some((theme.panel, 1.0)),
                        handle_rect.size(),
                    );
                    let response = eq.overlay_with_response(
                        handle,
                        handle_rect,
                        format!("device.eq.band.{band}"),
                    );
                    if response.hovered() || response.dragged() {
                        eq.set_cursor_icon(crate::shell::UiCursor::PointingHand);
                    }
                    if response.pressed() {
                        state
                            .ui
                            .last_touched_param
                            .insert(device.id, notwig_core::dsp::stock::band_param(band, 2));
                    }
                    if response.dragged() {
                        let delta = response.drag_delta();
                        let next_frequency = (frequency * 2.0_f64.powf(f64::from(delta.x) / 48.0))
                            .clamp(20.0, 20_000.0);
                        let next_gain = (gain - f64::from(delta.y) * 0.4).clamp(-24.0, 24.0);
                        state.ui.emit(UiIntent::SetParam {
                            device_id: device.id,
                            param_id: notwig_core::dsp::stock::band_param(band, 2),
                            value: ParamValue::F64(next_frequency),
                        });
                        state.ui.emit(UiIntent::SetParam {
                            device_id: device.id,
                            param_id: notwig_core::dsp::stock::band_param(band, 3),
                            value: ParamValue::F64(next_gain),
                        });
                    }
                    notwig_ui::widgets::tooltip(
                        &mut eq,
                        &response,
                        &format!("Band {} · {frequency:.0} Hz · {gain:+.1} dB", band + 1),
                    );
                }
                column.add(eq);
                column.label_with_style(
                    "EQ response",
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text_muted,
                    },
                );
            }
            if let Some(spec) = spec {
                if is_plugin {
                    let mut search = column.row(4.0, Padding::ZERO);
                    notwig_ui::widgets::text_edit_hint(
                        &mut search,
                        "device.param.search",
                        &mut state.ui.device_param_search,
                        "Search parameters",
                    );
                    if !state.ui.device_param_search.is_empty()
                        && search
                            .button_with_id("device.param.search.clear", "×")
                            .pressed()
                    {
                        state.ui.device_param_search.clear();
                    }
                    column.add(search);
                }
                let needle = state.ui.device_param_search.to_lowercase();
                let mut offset = vec2(0.0, state.ui.device_param_scroll);
                notwig_ui::widgets::scroll_area(
                    &mut column,
                    "device.param.scroll",
                    &mut offset,
                    140.0,
                    |area| {
                        let mut params = area.column(4.0, Padding::ZERO);
                        for param in spec
                            .params
                            .iter()
                            .filter(|param| {
                                needle.is_empty() || param.name.to_lowercase().contains(&needle)
                            })
                            .take(24)
                        {
                            let value = device
                                .param_values
                                .get(&param.id)
                                .cloned()
                                .unwrap_or_else(|| param.default.clone());
                            match param.kind {
                                ParamKind::Continuous => {
                                    let mut slider_value = value.as_f64().unwrap_or(0.0) as f32;
                                    let response = notwig_ui::widgets::slider(
                                        &mut params,
                                        format!("device.param.{}", param.id),
                                        &mut slider_value,
                                        param.range.min as f32,
                                        param.range.max as f32,
                                        180.0,
                                    );
                                    if response.dragged() || response.pressed() {
                                        state.ui.emit(UiIntent::SetParam {
                                            device_id: device.id,
                                            param_id: param.id,
                                            value: ParamValue::F64(f64::from(slider_value)),
                                        });
                                    }
                                    params.label_with_style(
                                        format!(
                                            "{} · {}",
                                            param.name,
                                            crate::shell::format_param(
                                                param.unit,
                                                f64::from(slider_value)
                                            )
                                        ),
                                        UiTextStyle {
                                            font: UiFont::proportional(11.0),
                                            color: theme.text_muted,
                                        },
                                    );
                                }
                                ParamKind::Bool => {
                                    let mut enabled = matches!(value, ParamValue::Bool(true));
                                    if notwig_ui::widgets::checkbox(
                                        &mut params,
                                        format!("device.param.{}", param.id),
                                        &param.name,
                                        &mut enabled,
                                    )
                                    .pressed()
                                    {
                                        state.ui.emit(UiIntent::SetParam {
                                            device_id: device.id,
                                            param_id: param.id,
                                            value: ParamValue::Bool(enabled),
                                        });
                                    }
                                }
                                ParamKind::Enum | ParamKind::Discrete => {
                                    let current = value.as_f64().unwrap_or(0.0) as u32;
                                    let count = param.range.enum_values.unwrap_or(1).max(1);
                                    if params
                                        .button_with_id(
                                            format!("device.param.{}", param.id),
                                            format!("{} · {}", param.name, current),
                                        )
                                        .pressed()
                                    {
                                        state.ui.emit(UiIntent::SetParam {
                                            device_id: device.id,
                                            param_id: param.id,
                                            value: ParamValue::EnumIndex((current + 1) % count),
                                        });
                                    }
                                }
                            }
                        }
                        area.add(params);
                    },
                );
                state.ui.device_param_scroll = offset.y;
            }
            if extension_panel {
                column.label_with_style(
                    "Device panel",
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text_muted,
                    },
                );
            }
        } else {
            column.label_with_style(
                "Select an Arrangement Lane to edit.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text_muted,
                },
            );
        }
        panel.add(column);
        panel.set_min_size(size);
        ui.add(panel);
        ui
    }
}

/// Compatibility name for the inlined drawing helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct BuilderDeviceEditorRegion;

impl BuilderDeviceEditorRegion {
    pub fn draw(&self, state: &mut crate::shell::CoreUiState<'_>, ui: UiBuilder) -> UiBuilder {
        CoreDeviceEditor.draw_region(state, ui)
    }
}
