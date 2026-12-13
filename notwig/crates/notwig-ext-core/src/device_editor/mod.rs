//! Device editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::shell::intent::UiIntent;
use crate::state::AppUiState;
use crate::state::OpenedEditor;
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ParamValue;
use notwig_core::ProjectDoc;
use notwig_core::dsp::{DeviceRegistry, ParamKind};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};
use teilbar_ui::UiBuilder;
pub const DEVICE_PANEL_LEAF_PREFIX: &str = "notwig.core.device_panel:";
const DEVICE_PANEL_HEIGHT: f32 = 240.0;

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
/// the document, runtime, registry and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceEditor;

impl DeviceEditor for CoreDeviceEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = cx.extension(crate::AppDocumentEp).get().await?;
        let registry = cx.extension(crate::AppDeviceRegistryEp).get().await?;
        let mut ui_state = AppUiState {
            shell: cx.extension(crate::AppShellEp).get().await?,
            timeline: cx.extension(crate::AppTimelineEp).get().await?,
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &registry, ui);
        cx.extension(crate::AppShellEp).set(ui_state.shell).await?;
        cx.extension(crate::AppTimelineEp)
            .set(ui_state.timeline)
            .await?;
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
    pub(crate) fn draw_region(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        registry: &DeviceRegistry,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        if state.shell.currently_opened != Some(OpenedEditor::DeviceEditor) {
            return ui;
        }
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let size = vec2(width, DEVICE_PANEL_HEIGHT);
        let mut panel = ui.stack(Padding::ZERO);
        panel.set_surface(notwig_ui::SurfaceStyle {
            fill: Some(theme.panel_light),
            ..Default::default()
        });
        panel.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            "Device Editor",
            UiTextStyle {
                font: UiFont::proportional(15.0),
                color: theme.text,
            },
        );

        let device_id = state.timeline.selection.primary_device();
        let device = device_id.and_then(|id| doc.devices.get(&id).cloned());
        let track = state
            .timeline
            .selection
            .primary_track()
            .and_then(|id| doc.tracks.get(&id).cloned());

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
            if let Some(track) = &track
                && let Some(chain) = doc.chains.get(&track.main_chain).cloned()
            {
                let mut row = column.row(4.0, Padding::ZERO);
                for id in &chain.devices {
                    let Some(item) = doc.devices.get(id) else {
                        continue;
                    };
                    let name = item.name.clone().unwrap_or_else(|| item.type_id.clone());
                    if row
                        .button_with_id(format!("device.chain.{id}"), name)
                        .pressed()
                    {
                        state.emit(UiIntent::SelectDevice(*id));
                    }
                }
                column.add(row);
            }

            let spec = registry.resolve_latest(&device.type_id).cloned();
            let extension_panel = matches!(
                crate::device_editor::renderer::device_renderer(spec.as_ref()),
                crate::device_editor::renderer::DeviceRendererKind::Extension(_)
            );
            if device.type_id == notwig_core::dsp::stock::EQ_TYPE_ID {
                let size = vec2(300.0, 70.0);
                let mut eq = column.stack(Padding::ZERO);
                eq.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
                let points = (0..=32)
                    .map(|index| {
                        let t = index as f32 / 32.0;
                        let gain = ((t - 0.5) * std::f32::consts::PI * 2.0).sin() * 12.0;
                        Pos2::new(t * size.x, size.y * 0.5 - gain)
                    })
                    .collect();
                eq.paint_line(points, theme.accent, 1.5, size);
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
                let mut params = column.column(4.0, Padding::ZERO);
                for param in spec.params.iter().take(8) {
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
                                state.emit(UiIntent::SetParam {
                                    device_id: device.id,
                                    param_id: param.id,
                                    value: ParamValue::F64(f64::from(slider_value)),
                                });
                            }
                            params.label_with_style(
                                param.name.clone(),
                                UiTextStyle {
                                    font: UiFont::proportional(11.0),
                                    color: theme.text_muted,
                                },
                            );
                        }
                        _ => {
                            params.label_with_style(
                                format!("{}: {value:?}", param.name),
                                UiTextStyle {
                                    font: UiFont::proportional(11.0),
                                    color: theme.text_muted,
                                },
                            );
                        }
                    }
                }
                column.add(params);
            }
            if extension_panel {
                column.label_with_style(
                    "Device panel",
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text_muted,
                    },
                );
                column.guest_egui(
                    format!("{}{}", DEVICE_PANEL_LEAF_PREFIX, device.id),
                    vec2(300.0, 120.0),
                );
            }
        } else {
            column.label_with_style(
                "No device selected. Choose a device in the arranger.",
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
    pub fn draw(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        registry: &DeviceRegistry,
        ui: UiBuilder,
    ) -> UiBuilder {
        CoreDeviceEditor.draw_region(state, doc, registry, ui)
    }
}
