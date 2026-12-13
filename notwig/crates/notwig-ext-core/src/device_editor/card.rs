//! Horizontal device-chain cards for the device editor.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    DEVICE_CARD_HEIGHT, DEVICE_PANEL_LEAF_PREFIX, HANDLE_WIDTH, renderer::DeviceRendererKind,
};
use crate::shell::AppUiState;
use crate::shell::intent::UiIntent;
use egui::emath::{Pos2, Rect, Vec2, vec2};
use egui::pos2;
use notwig_core::dsp::{DeviceRegistry, DeviceSpec, ParamKind};
use notwig_core::{DeviceChainId, DeviceId, ParamValue, ProjectDoc, TrackId};
use notwig_ui::Theme;
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use notwig_ui::ui_scope;
use teilbar_ui::{UiBuilder, UiInput};

const INSERTION_WIDTH: f32 = 18.0;
const DEPTH_COLORS: [UiColor; 5] = [
    UiColor::rgb(96, 158, 240),
    UiColor::rgb(96, 210, 120),
    UiColor::rgb(232, 164, 88),
    UiColor::rgb(186, 128, 236),
    UiColor::rgb(84, 204, 204),
];

#[derive(Debug, Default)]
pub(crate) struct DeviceEditorView {
    pub(crate) scroll_x: f32,
    collapsed_devices: BTreeSet<DeviceId>,
    closed_chains: BTreeSet<DeviceId>,
    drag: Option<DeviceDrag>,
    insertions: Vec<DeviceInsertion>,
    param_search: BTreeMap<DeviceId, String>,
    param_scroll: BTreeMap<DeviceId, Vec2>,
}

#[derive(Debug, Clone, Copy)]
struct DeviceDrag {
    device_id: DeviceId,
    source_chain: DeviceChainId,
    origin: usize,
    target: Option<(DeviceChainId, usize)>,
}

#[derive(Debug, Clone, Copy)]
struct DeviceInsertion {
    chain_id: DeviceChainId,
    index: usize,
    rect: Rect,
}

pub(crate) fn device_chain(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    registry: &DeviceRegistry,
    view: &mut DeviceEditorView,
    chain_id: DeviceChainId,
    depth: usize,
) {
    let Some(chain) = doc.chains.get(&chain_id) else {
        return;
    };
    if depth == 0 {
        view.insertions.clear();
    }
    for (index, device_id) in chain.devices.iter().enumerate() {
        insertion_point(ui, state, view, chain_id, index, depth);
        let Some(device) = doc.devices.get(device_id) else {
            continue;
        };
        let spec = registry.resolve_latest(&device.type_id);
        let show_children = device_card(ui, state, doc, view, device, spec, chain_id, index, depth);
        if show_children {
            for child in &device.child_chains {
                device_chain(ui, state, doc, registry, view, *child, depth + 1);
            }
        }
    }
    insertion_point(ui, state, view, chain_id, chain.devices.len(), depth);
}

fn insertion_point(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    view: &mut DeviceEditorView,
    chain_id: DeviceChainId,
    index: usize,
    depth: usize,
) {
    let theme = Theme::default();
    let target = view.drag.and_then(|drag| drag.target) == Some((chain_id, index));
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(INSERTION_WIDTH, DEVICE_CARD_HEIGHT)),
        if target {
            theme.accent_dim
        } else {
            UiColor::rgba(0, 0, 0, 0)
        },
        3.0,
    );
    stack.paint_text(
        pos2(INSERTION_WIDTH * 0.5 - 3.0, DEVICE_CARD_HEIGHT * 0.5 - 8.0),
        Icon::Plus.glyph().to_string(),
        UiTextStyle {
            font: UiFont::monospace(13.0),
            color: if target {
                theme.accent
            } else {
                theme.text_muted
            },
        },
    );
    stack.set_min_size(vec2(INSERTION_WIDTH, DEVICE_CARD_HEIGHT));
    let id = format!("device.insert.{chain_id}.{depth}.{index}");
    let response = ui.add_with_response(stack, id);
    if let Some(pointer) = ui.input().pointer_pos
        && response.rect.expand(2.0).contains(pointer)
    {
        if let Some(drag) = &mut view.drag {
            drag.target = Some((chain_id, index));
        }
    }
    if response.hovered() {
        notwig_ui::widgets::tooltip(ui, &response, "Insert device");
    }
    if response.clicked() {
        if let Some(track) = state.timeline.selection.primary_track() {
            state.open_device_browser(track, chain_id, index);
        }
    }
    view.insertions.push(DeviceInsertion {
        chain_id,
        index,
        rect: response.rect,
    });
}

#[allow(clippy::too_many_arguments)]
fn device_card(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    view: &mut DeviceEditorView,
    device: &notwig_core::DeviceInstance,
    spec: Option<&DeviceSpec>,
    chain_id: DeviceChainId,
    index: usize,
    depth: usize,
) -> bool {
    let theme = Theme::default();
    let collapsed = view.collapsed_devices.contains(&device.id);
    let width = if collapsed {
        HANDLE_WIDTH
    } else {
        super::renderer::card_width(spec).max(160.0)
    };
    let height = DEVICE_CARD_HEIGHT - 2.0;
    let selected = state.timeline.selection.devices.contains(&device.id);
    let mut card = ui.stack(Padding::ZERO);
    card.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(width, height)),
        theme.panel,
        6.0,
    );
    card.paint_rect_stroke(
        Rect::from_min_size(Pos2::ZERO, vec2(width, height)),
        if selected { theme.accent } else { theme.grid },
        1.0,
        6.0,
    );
    card.set_min_size(vec2(width, height));

    let power_pressed;
    let handle_drag_started;
    let handle_double_clicked;
    let handle_clicked;
    let mut show_children = false;

    ui_scope!(card.row(0.0, Padding::ZERO), {
        let mut handle = card.stack(Padding::ZERO);
        handle.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(HANDLE_WIDTH, height)),
            theme.panel_light,
            5.0,
        );
        handle.set_min_size(vec2(HANDLE_WIDTH, height));
        let power_rect = Rect::from_min_size(pos2(6.0, 14.0), vec2(20.0, 20.0));
        let mut power = handle.child_at(power_rect);
        let power_response = crate::draw_helpers::icon_button_sized(
            &mut power,
            &format!("device.bypass.{}", device.id),
            Icon::Power,
            !device.bypass,
            vec2(20.0, 20.0),
            false,
        );
        handle.add_at(power_rect, power);
        notwig_ui::widgets::tooltip(&mut handle, &power_response, "Deactivate device");
        power_pressed = power_response.pressed();

        let name = device
            .name
            .clone()
            .unwrap_or_else(|| device.type_id.clone())
            .to_uppercase();
        let mut chars = name.chars().take(18);
        let mut y = 52.0;
        for character in chars.by_ref() {
            if y > height - 14.0 {
                break;
            }
            handle.paint_text(
                pos2(11.0, y),
                character.to_string(),
                UiTextStyle {
                    font: UiFont::monospace(9.0),
                    color: if device.bypass {
                        theme.text_muted
                    } else {
                        theme.text
                    },
                },
            );
            y += 10.0;
        }

        let handle_response =
            card.add_with_response(handle, format!("device.handle.{}", device.id));
        handle_drag_started = handle_response.drag_started();
        handle_double_clicked = handle_response.double_clicked();
        handle_clicked = handle_response.clicked();
        if device.kind == notwig_core::DeviceKind::Container {
            show_children = !collapsed && !view.closed_chains.contains(&device.id);
        }

        if !collapsed {
            ui_scope!(
                card.child_sized(vec2(width - HANDLE_WIDTH, height - 2.0)),
                {
                    let body_width = width - HANDLE_WIDTH;
                    card.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, vec2(body_width, height - 2.0)),
                        theme.panel,
                        5.0,
                    );
                    if let Some(tag) = plugin_kind(&device.type_id) {
                        card.label_with_style(
                            tag,
                            UiTextStyle {
                                font: UiFont::monospace(8.0),
                                color: theme.text_muted,
                            },
                        );
                    }
                    ui_scope!(card.column(6.0, Padding::same(8.0)), {
                        if device.kind == notwig_core::DeviceKind::Container {
                            let color = DEPTH_COLORS[depth % DEPTH_COLORS.len()];
                            let label = if show_children { "CHAIN" } else { "CHAIN +" };
                            let mut chain_button = card.stack(Padding::ZERO);
                            chain_button.paint_rect_filled(
                                Rect::from_min_size(Pos2::ZERO, vec2(84.0, 24.0)),
                                theme.panel_light,
                                4.0,
                            );
                            chain_button.paint_rect_stroke(
                                Rect::from_min_size(Pos2::ZERO, vec2(84.0, 24.0)),
                                color,
                                2.0,
                                4.0,
                            );
                            chain_button.label_centered(
                                label,
                                UiTextStyle {
                                    font: UiFont::proportional(12.0),
                                    color,
                                },
                                vec2(84.0, 24.0),
                            );
                            chain_button.set_min_size(vec2(84.0, 24.0));
                            if card
                                .add_with_response(
                                    chain_button,
                                    format!("device.chain.toggle.{}", device.id),
                                )
                                .pressed()
                            {
                                if view.closed_chains.contains(&device.id) {
                                    view.closed_chains.remove(&device.id);
                                } else {
                                    view.closed_chains.insert(device.id);
                                }
                            }
                        }
                        if matches!(
                            super::renderer::device_renderer(spec),
                            DeviceRendererKind::Extension(_)
                        ) {
                            card.guest_egui(
                                format!("{}{}", DEVICE_PANEL_LEAF_PREFIX, device.id),
                                vec2(body_width - 20.0, height - 42.0),
                            );
                        } else {
                            device_body(card, state, device, spec, view);
                        }
                    });
                }
            );
        }
    });
    ui.add(card);

    let additive = ui.input().command || ui.input().shift;
    if power_pressed {
        state.emit(UiIntent::SetDeviceBypass {
            device_id: device.id,
            bypass: !device.bypass,
        });
    } else if handle_double_clicked {
        if view.collapsed_devices.contains(&device.id) {
            view.collapsed_devices.remove(&device.id);
        } else {
            view.collapsed_devices.insert(device.id);
        }
    } else if handle_clicked {
        if let Some(track) = primary_track(doc, state) {
            state
                .timeline
                .selection
                .select_device(device.id, track, additive);
        }
        if !additive {
            state.emit(UiIntent::SelectDevice(device.id));
        }
    } else if handle_drag_started {
        if let Some(track) = primary_track(doc, state) {
            state
                .timeline
                .selection
                .select_device(device.id, track, false);
        }
        view.drag = Some(DeviceDrag {
            device_id: device.id,
            source_chain: chain_id,
            origin: index,
            target: Some((chain_id, index)),
        });
    }
    show_children
}

fn primary_track(doc: &ProjectDoc, state: &AppUiState) -> Option<TrackId> {
    state
        .timeline
        .selection
        .primary_track()
        .filter(|id| doc.tracks.contains_key(id))
        .or_else(|| doc.track_order.depth_first().first().copied())
}

fn device_body(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    device: &notwig_core::DeviceInstance,
    spec: Option<&DeviceSpec>,
    view: &mut DeviceEditorView,
) {
    let theme = Theme::default();
    let Some(spec) = spec else {
        ui.label_with_style(
            "Unknown device",
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: theme.text_muted,
            },
        );
        return;
    };
    match super::renderer::device_renderer(Some(spec)) {
        DeviceRendererKind::Eq => eq_body(ui, state, device, spec),
        DeviceRendererKind::Tool
        | DeviceRendererKind::Chain
        | DeviceRendererKind::Generic
        | DeviceRendererKind::Extension(_) => {
            param_body(ui, state, device, spec, view);
        }
    }
}

fn param_body(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    device: &notwig_core::DeviceInstance,
    spec: &DeviceSpec,
    view: &mut DeviceEditorView,
) {
    let theme = Theme::default();
    let search = view.param_search.entry(device.id).or_default();
    notwig_ui::widgets::text_edit_hint(
        ui,
        format!("device.param.search.{}", device.id),
        search,
        "Search parameters",
    );
    let needle = search.to_lowercase();
    let height = (ui.available_size().y - 8.0).max(40.0);
    let scroll = view.param_scroll.entry(device.id).or_default();
    notwig_ui::widgets::scroll_area(
        ui,
        format!("device.param.scroll.{}", device.id),
        scroll,
        height,
        |list| {
            for param in &spec.params {
                if !needle.is_empty() && !param.name.to_lowercase().contains(&needle) {
                    continue;
                }
                let value = device
                    .param_values
                    .get(&param.id)
                    .cloned()
                    .unwrap_or_else(|| param.default.clone());
                ui_scope!(list.row(6.0, Padding::ZERO), {
                    match param.kind {
                        ParamKind::Continuous | ParamKind::Discrete => {
                            let mut number = value.as_f64().unwrap_or(0.0) as f32;
                            let response = notwig_ui::widgets::knob(
                                list,
                                format!("device.param.{}.{}", device.id, param.id),
                                &mut number,
                                param.range.min as f32,
                                param.range.max as f32,
                            );
                            if response.dragged() {
                                state.emit(UiIntent::SetParam {
                                    device_id: device.id,
                                    param_id: param.id,
                                    value: ParamValue::F64(f64::from(number)),
                                });
                            }
                            list.label_with_style(
                                format!(
                                    "{} · {}",
                                    param.name,
                                    notwig_ui::format::format_param(param.unit, f64::from(number))
                                ),
                                UiTextStyle {
                                    font: UiFont::proportional(11.0),
                                    color: theme.text,
                                },
                            );
                        }
                        ParamKind::Bool => {
                            let on = matches!(value, ParamValue::Bool(true));
                            let response = list.button_with_id(
                                format!("device.param.{}.{}", device.id, param.id),
                                if on { "On" } else { "Off" },
                            );
                            if response.pressed() {
                                state.emit(UiIntent::SetParam {
                                    device_id: device.id,
                                    param_id: param.id,
                                    value: ParamValue::Bool(!on),
                                });
                            }
                            list.label_with_style(
                                &param.name,
                                UiTextStyle {
                                    font: UiFont::proportional(11.0),
                                    color: theme.text_muted,
                                },
                            );
                        }
                        ParamKind::Enum => {
                            let index = match value {
                                ParamValue::EnumIndex(index) => index,
                                _ => 0,
                            };
                            let response = list.button_with_id(
                                format!("device.param.{}.{}", device.id, param.id),
                                format!("{} · {}", param.name, index),
                            );
                            if response.pressed() {
                                let values = param
                                    .range
                                    .enum_values
                                    .unwrap_or_else(|| param.range.max as u32 + 1);
                                let next = if index + 1 >= values { 0 } else { index + 1 };
                                state.emit(UiIntent::SetParam {
                                    device_id: device.id,
                                    param_id: param.id,
                                    value: ParamValue::EnumIndex(next),
                                });
                            }
                        }
                    }
                });
            }
        },
    );
}

fn eq_body(
    ui: &mut UiBuilder,
    _state: &mut AppUiState,
    _device: &notwig_core::DeviceInstance,
    spec: &DeviceSpec,
) {
    let theme = Theme::default();
    let width = ui.available_size().x.max(120.0);
    let size = vec2(width, 70.0);
    let mut eq = ui.stack(Padding::ZERO);
    eq.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.extreme_bg, 0.0);
    let points = (0..=64)
        .map(|index| {
            let t = index as f32 / 64.0;
            let gain = ((t - 0.5) * std::f32::consts::PI * 2.0).sin() * 12.0;
            Pos2::new(t * size.x, size.y * 0.5 - gain)
        })
        .collect();
    eq.paint_line(points, theme.accent, 1.5, size);
    eq.set_min_size(size);
    ui.add(eq);
    ui.label_with_style(
        spec.name.clone(),
        UiTextStyle {
            font: UiFont::proportional(11.0),
            color: theme.text_muted,
        },
    );
}

fn plugin_kind(type_id: &str) -> Option<&'static str> {
    [
        ("vst3.", "VST3"),
        ("vst2.", "VST"),
        ("au3.", "AU3"),
        ("au.", "AU"),
        ("clap.", "CLAP"),
        ("lv2.", "LV2"),
    ]
    .into_iter()
    .find_map(|(prefix, label)| type_id.starts_with(prefix).then_some(label))
}

pub(crate) fn finish_device_drag(
    state: &mut AppUiState,
    view: &mut DeviceEditorView,
    input: &UiInput,
) {
    let Some(drag) = view.drag else {
        return;
    };
    if !input.pointer_released {
        if !input.pointer_down {
            view.drag = None;
        }
        return;
    }
    let mut target = drag.target;
    if let Some(pointer) = input.pointer_pos
        && let Some(nearest) = nearest_insertion(&view.insertions, pointer)
    {
        target = Some((nearest.chain_id, nearest.index));
    }
    view.drag = None;
    let Some((to_chain, mut index)) = target else {
        return;
    };
    if to_chain == drag.source_chain {
        if index == drag.origin || index == drag.origin + 1 {
            return;
        }
        if drag.origin < index {
            index -= 1;
        }
    }
    state.emit(UiIntent::MoveDevice {
        device_id: drag.device_id,
        to_chain,
        index,
    });
}

fn nearest_insertion(insertions: &[DeviceInsertion], pointer: Pos2) -> Option<DeviceInsertion> {
    insertions
        .iter()
        .filter(|insertion| {
            pointer.x >= insertion.rect.left() - 24.0 && pointer.x <= insertion.rect.right() + 24.0
        })
        .min_by(|a, b| {
            let da = (pointer.x - a.rect.center().x).abs();
            let db = (pointer.x - b.rect.center().x).abs();
            da.total_cmp(&db)
        })
        .copied()
}
