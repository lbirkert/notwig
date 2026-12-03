//! Builder-based device editor panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ParamValue;
use notwig_core::dsp::ParamKind;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

use crate::intent::UiIntent;
use crate::regions::DeviceEditorRegion;
use crate::state::OpenedEditor;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

const PANEL_HEIGHT: f32 = 240.0;

/// Device editor drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderDeviceEditorRegion;

impl DeviceEditorRegion for BuilderDeviceEditorRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        if state.ui.currently_opened != Some(OpenedEditor::DeviceEditor) {
            return Task::ready(Ok(ui));
        }
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let size = vec2(width, PANEL_HEIGHT);
        let mut panel = ui.stack(Padding::ZERO);
        panel.rect_filled(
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
            if let Some(track) = &track
                && let Some(chain) = state.doc.chains.get(&track.main_chain)
            {
                let mut row = column.row(4.0, Padding::ZERO);
                for id in &chain.devices {
                    let Some(item) = state.doc.devices.get(id) else {
                        continue;
                    };
                    let name = item.name.clone().unwrap_or_else(|| item.type_id.clone());
                    if row
                        .button_with_id(format!("device.chain.{id}"), name)
                        .pressed()
                    {
                        state.ui.emit(UiIntent::SelectDevice(*id));
                    }
                }
                column.add(row);
            }

            let spec = state.ui.registry.resolve_latest(&device.type_id).cloned();
            if device.type_id == notwig_core::dsp::stock::EQ_TYPE_ID {
                let size = vec2(300.0, 70.0);
                let mut eq = column.stack(Padding::ZERO);
                eq.rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
                let points = (0..=32)
                    .map(|index| {
                        let t = index as f32 / 32.0;
                        let gain = ((t - 0.5) * std::f32::consts::PI * 2.0).sin() * 12.0;
                        Pos2::new(t * size.x, size.y * 0.5 - gain)
                    })
                    .collect();
                eq.line(points, theme.accent, 1.5, size);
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
                                state.ui.emit(UiIntent::SetParam {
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
            let mut panel_area = column.stack(Padding::ZERO);
            let panel_size = vec2(300.0, 40.0);
            panel_area.rect_filled(
                Rect::from_min_size(Pos2::ZERO, panel_size),
                theme.panel,
                3.0,
            );
            panel_area.label_with_style(
                "Device panel host",
                UiTextStyle {
                    font: UiFont::proportional(11.0),
                    color: theme.text_muted,
                },
            );
            column.add(panel_area);
        } else {
            column.label_with_style(
                "No device selected. Choose a device in the arranger.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text_muted,
                },
            );
        }
        if state.ui.device_browser.is_some() {
            let specs: Vec<_> = state
                .ui
                .registry
                .iter()
                .map(|spec| (spec.name.clone(), spec.type_id.clone(), spec.kind))
                .collect();
            let (track_id, chain_id, insert_index) = {
                let browser = state.ui.device_browser.as_ref().expect("browser exists");
                (browser.track_id, browser.chain_id, browser.index)
            };
            let mut browser_ui = column.column(4.0, Padding::same(6.0));
            let _ = notwig_ui::widgets::text_edit(
                &mut browser_ui,
                "device.browser.search",
                &mut state
                    .ui
                    .device_browser
                    .as_mut()
                    .expect("browser exists")
                    .search,
            );
            let query = state
                .ui
                .device_browser
                .as_ref()
                .expect("browser exists")
                .search
                .to_lowercase();
            let mut inserted = None;
            for (name, type_id, kind) in specs
                .iter()
                .filter(|(name, type_id, _)| {
                    query.is_empty()
                        || name.to_lowercase().contains(&query)
                        || type_id.to_lowercase().contains(&query)
                })
                .take(8)
            {
                if browser_ui
                    .button_with_id(format!("device.browser.{type_id}"), name)
                    .pressed()
                {
                    inserted = Some((type_id.clone(), *kind));
                }
            }
            if browser_ui
                .button_with_id("device.browser.close", "Close")
                .pressed()
            {
                inserted = Some((String::new(), notwig_core::DeviceKind::AudioFx));
            }
            column.add(browser_ui);
            match inserted {
                Some((type_id, kind)) if !type_id.is_empty() => {
                    state.ui.emit(UiIntent::InsertStockDevice {
                        track_id,
                        chain_id,
                        type_id,
                        kind,
                        index: Some(insert_index),
                    });
                    state.ui.device_browser = None;
                }
                Some(_) => state.ui.device_browser = None,
                None => {}
            }
        }
        panel.add(column);
        ui.add(panel);
        Task::ready(Ok(ui))
    }
}
