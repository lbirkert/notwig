//! Left sidebar region extension definition.

use crate::state::{AppUiState, AudioSettingsView, MetersView};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ProjectDoc;
use notwig_core::dsp::DeviceRegistry;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use std::sync::{Arc, Mutex};
use teilbar_ui::UiBuilder;
const TRACK_COLORS: [[u8; 3]; 30] = [
    [86, 86, 88],
    [120, 121, 124],
    [164, 166, 170],
    [96, 128, 194],
    [116, 96, 176],
    [176, 108, 72],
    [184, 152, 88],
    [92, 164, 112],
    [214, 95, 91],
    [192, 74, 154],
    [224, 123, 64],
    [232, 168, 62],
    [212, 210, 86],
    [143, 203, 96],
    [86, 190, 146],
    [68, 188, 202],
    [82, 156, 226],
    [103, 124, 228],
    [143, 106, 226],
    [195, 100, 220],
    [250, 129, 140],
    [246, 146, 88],
    [244, 190, 89],
    [218, 222, 88],
    [162, 214, 96],
    [90, 204, 112],
    [77, 200, 160],
    [68, 198, 209],
    [81, 166, 232],
    [125, 139, 238],
];

use crate::PACK;

use teilbar::prelude::*;

/// Draws the sidebar through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Sidebar {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the sidebar.
#[teilbar_ext_point(PACK, Sidebar, count = 1)]
pub struct SidebarEp;

/// Core implementation: draws the sidebar directly with
/// the document, runtime, registry and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Default)]
pub struct CoreSidebar {
    scroll: Arc<Mutex<egui::Vec2>>,
}

impl Sidebar for CoreSidebar {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::take::<notwig_core::ProjectDoc>(cx);
        let meters = crate::state::take::<crate::state::MetersView>(cx);
        let audio_settings = crate::state::take::<crate::state::AudioSettingsView>(cx);
        let registry = crate::state::take::<notwig_core::dsp::DeviceRegistry>(cx);
        let mut ui_state = AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
            analyzer: crate::state::take::<crate::state::AppAnalyzerState>(cx),
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &meters, &audio_settings, &registry, ui);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.timeline);
        crate::state::store(cx, ui_state.editors);
        crate::state::store(cx, ui_state.analyzer);
        Ok(result)
    }
}

/// Registers the sidebar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SidebarEp);
    pack.adds(SidebarEp, CoreSidebar::default);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreSidebar {
    pub(crate) fn draw_region(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        meters: &MetersView,
        audio_settings: &AudioSettingsView,
        registry: &DeviceRegistry,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        ui_scope!(ui.stack(Padding::ZERO), {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                theme.panel_light,
                0.0,
            );
            // Baseline pane border: 1px top and right edge.
            let border = UiColor::rgb(60, 60, 60);
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, vec2(width, 1.0)),
                border,
                0.0,
            );
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::new(width - 1.0, 0.0), vec2(1.0, height)),
                border,
                0.0,
            );
            let mut scroll = *self.scroll.lock().unwrap();
            notwig_ui::widgets::scroll_area(
                ui,
                "sidebar.scroll",
                &mut scroll,
                (height - 16.0).max(1.0),
                |list| {
                    ui_scope!(list.column(6.0, Padding::same(8.0)), {
                        content(list, state, doc, meters, audio_settings, registry, theme);
                    });
                },
            );
            *self.scroll.lock().unwrap() = scroll;
            ui.set_min_size(size);
        });
        ui
    }
}

/// Compatibility name for the inlined drawing helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct BuilderSidebarRegion;

impl BuilderSidebarRegion {
    pub fn draw(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        meters: &MetersView,
        audio_settings: &AudioSettingsView,
        registry: &DeviceRegistry,
        ui: UiBuilder,
    ) -> UiBuilder {
        CoreSidebar::default().draw_region(state, doc, meters, audio_settings, registry, ui)
    }
}

fn heading(theme: Theme) -> UiTextStyle {
    UiTextStyle {
        font: UiFont::proportional(14.0),
        color: theme.text,
    }
}

fn muted(theme: Theme) -> UiTextStyle {
    UiTextStyle {
        font: UiFont::proportional(11.0),
        color: theme.text_muted,
    }
}

fn content(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    meters: &MetersView,
    audio_settings: &AudioSettingsView,
    registry: &DeviceRegistry,
    theme: Theme,
) {
    let selection = state.timeline.selection.clone();
    if let Some(device_id) = selection.devices.primary() {
        device_content(ui, state, doc, registry, theme, device_id);
        return;
    }
    if let Some(clip_id) = selection.clips.primary() {
        clip_content(ui, state, doc, theme, clip_id);
        return;
    }
    if let Some(time) = &selection.time {
        time_content(ui, doc, theme, time);
        return;
    }
    if let Some(track_id) = selection.tracks.primary() {
        track_content(
            ui,
            state,
            doc,
            meters,
            audio_settings,
            registry,
            theme,
            track_id,
        );
        return;
    }
    ui.label_with_style(
        "No selection. Click a track, clip, or device.",
        muted(theme),
    );
}

fn track_content(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    meters: &MetersView,
    audio_settings: &AudioSettingsView,
    registry: &DeviceRegistry,
    theme: Theme,
    track_id: notwig_core::TrackId,
) {
    let Some(track) = doc.tracks.get(&track_id).cloned() else {
        return;
    };
    let selected_tracks = state
        .timeline
        .selection
        .tracks
        .iter()
        .copied()
        .collect::<Vec<_>>();
    if selected_tracks.len() > 1 {
        ui.label_with_style(
            format!("{} tracks selected", selected_tracks.len()),
            muted(theme),
        );
        ui_scope!(ui.column(2.0, Padding::ZERO), {
            for id in selected_tracks {
                let Some(other) = doc.tracks.get(&id) else {
                    continue;
                };
                let label = if id == track_id {
                    format!("> {}", other.name)
                } else {
                    other.name.clone()
                };
                if ui
                    .button_with_id(format!("info.track.select.{id}"), label)
                    .pressed()
                {
                    state.emit(crate::shell::intent::UiIntent::SelectTrack(id));
                }
            }
        });
        ui.separator();
    }
    ui_scope!(ui.row(6.0, Padding::ZERO), {
        ui.label_with_style(track.name.clone(), heading(theme));
        ui.spacer(vec2(120.0, 0.0));
        let mut power = ui.stack(Padding::ZERO);
        power.label_centered(
            crate::shell::Icon::Power.glyph().to_string(),
            UiTextStyle {
                font: UiFont {
                    family: UiFontFamily::Name("Lucide".into()),
                    size: 14.0,
                },
                color: theme.text_muted,
            },
            vec2(24.0, 24.0),
        );
        power.set_min_size(vec2(24.0, 24.0));
        let power_response = ui.add_with_response(power, "info.track.power");
        if power_response.pressed() {
            state.emit(crate::shell::intent::UiIntent::SetTrackActive {
                track_id,
                active: !track.active,
            });
        }
        notwig_ui::widgets::tooltip(
            ui,
            &power_response,
            if track.active {
                "Deactivate track"
            } else {
                "Activate track"
            },
        );
    });
    let kind_label = match track.kind {
        notwig_core::TrackKind::Audio => "AUDIO TRACK",
        notwig_core::TrackKind::Instrument => "INSTRUMENT TRACK",
        notwig_core::TrackKind::Group => "GROUP TRACK",
        notwig_core::TrackKind::BusFx => "FX TRACK",
        notwig_core::TrackKind::Master => "MASTER TRACK",
    };
    ui.label_with_style(
        kind_label,
        UiTextStyle {
            font: UiFont::proportional(10.0),
            color: if track.active {
                theme.text_muted
            } else {
                theme.grid
            },
        },
    );
    let mut name = track.name.clone();
    notwig_ui::widgets::text_edit(ui, "info.track.name", &mut name);
    if name != track.name {
        state.emit(crate::shell::intent::UiIntent::RenameTrack { track_id, name });
    }
    ui_scope!(ui.horizontal_wrapped(2.0, Padding::ZERO), {
        for (index, color) in TRACK_COLORS.into_iter().enumerate() {
            let ui_color = UiColor::rgb(color[0], color[1], color[2]);
            let shown = track.color.is_some_and(|current| {
                current.r == color[0] && current.g == color[1] && current.b == color[2]
            });
            let mut swatch = ui.stack(Padding::ZERO);
            let size = vec2(18.0, 16.0);
            swatch.paint_rect(
                Rect::from_min_size(Pos2::ZERO, size),
                Some(ui_color),
                if shown {
                    Some((UiColor::rgb(255, 255, 255), 2.0))
                } else {
                    None
                },
                2.0,
            );
            swatch.set_min_size(size);
            if ui
                .add_with_response(swatch, format!("info.track.color.{index}"))
                .pressed()
            {
                let selected = notwig_ext_core::Color {
                    r: color[0],
                    g: color[1],
                    b: color[2],
                    a: 255,
                };
                state.emit(crate::shell::intent::UiIntent::SetTrackColor {
                    track_id,
                    color: Some(selected),
                });
            }
        }
        let inherit_shown = track.color.is_none();
        let mut inherit = ui.stack(Padding::ZERO);
        inherit.paint_rect(
            Rect::from_min_size(Pos2::ZERO, vec2(18.0, 16.0)),
            Some(UiColor::rgb(22, 24, 29)),
            if inherit_shown {
                Some((UiColor::rgb(255, 255, 255), 2.0))
            } else {
                None
            },
            2.0,
        );
        inherit.set_min_size(vec2(18.0, 16.0));
        if ui
            .add_with_response(inherit, "info.track.color.clear")
            .pressed()
        {
            state.emit(crate::shell::intent::UiIntent::SetTrackColor {
                track_id,
                color: None,
            });
        }
    });
    let mut comment = track.comment.clone();
    notwig_ui::widgets::text_edit_rows_hint(
        ui,
        "info.track.comment",
        &mut comment,
        "Add a note for this track",
        4,
    );
    if comment != track.comment {
        state.emit(crate::shell::intent::UiIntent::SetTrackComment { track_id, comment });
    }
    if track.kind == notwig_core::TrackKind::Audio {
        ui.separator();
        ui.label_with_style("INPUT", heading(theme));
        let input_channels = audio_settings
            .current
            .channels
            .iter()
            .filter(|channel| channel.direction == crate::state::AudioChannelDirection::Input)
            .cloned()
            .collect::<Vec<_>>();
        if input_channels.is_empty() {
            ui.label_with_style("No inputs configured in Audio Settings.", muted(theme));
        } else {
            ui.label_with_style("Audio input", muted(theme));
            let input_labels: Vec<String> = input_channels
                .iter()
                .map(|channel| format!("{} · {}", channel.name, channel.format.label()))
                .collect();
            let input_refs: Vec<Option<notwig_core::tracks::AudioInputRef>> = input_channels
                .iter()
                .map(|channel| {
                    Some(notwig_core::tracks::AudioInputRef {
                        driver: channel.driver.clone(),
                        device: channel.device.clone(),
                        channel: channel.left_channel,
                        channels: channel.format.channel_count(),
                        right_channel: channel.right_channel,
                    })
                })
                .chain(std::iter::once(None))
                .collect();
            let input_options: Vec<&str> = input_labels
                .iter()
                .map(String::as_str)
                .chain(std::iter::once("Clear input"))
                .collect();
            let input_initial = track
                .io
                .audio_input
                .as_ref()
                .and_then(|input| {
                    input_refs
                        .iter()
                        .position(|candidate| candidate.as_ref() == Some(input))
                })
                .unwrap_or(input_refs.len() - 1);
            let (mut input_index, mut input_open) = state
                .shell
                .combo_states
                .get("info.track.input")
                .copied()
                .unwrap_or((input_initial, false));
            let _ = teilbar_ui::widgets::combo_box_sized(
                ui,
                "info.track.input",
                &mut input_index,
                &mut input_open,
                &input_options,
                120.0,
            );
            if input_index != input_initial {
                state.emit(crate::shell::intent::UiIntent::SetTrackInput {
                    track_id,
                    input: input_refs[input_index.min(input_refs.len() - 1)].clone(),
                });
            }
            state
                .shell
                .combo_states
                .insert("info.track.input".to_owned(), (input_index, input_open));
        }
        let monitor_modes = [
            notwig_core::MonitorMode::Disabled,
            notwig_core::MonitorMode::Enabled,
            notwig_core::MonitorMode::LowLatency,
        ];
        ui.separator();
        ui.label_with_style("MONITORING", heading(theme));
        let monitor_labels: Vec<&str> = monitor_modes.iter().map(|mode| mode.label()).collect();
        let monitor_initial = monitor_modes
            .iter()
            .position(|mode| *mode == track.io.monitor)
            .unwrap_or(0);
        let (mut monitor_index, mut monitor_open) = state
            .shell
            .combo_states
            .get("info.track.monitor")
            .copied()
            .unwrap_or((monitor_initial, false));
        let _ = teilbar_ui::widgets::combo_box_sized(
            ui,
            "info.track.monitor",
            &mut monitor_index,
            &mut monitor_open,
            &monitor_labels,
            120.0,
        );
        if monitor_index != monitor_initial {
            state.emit(crate::shell::intent::UiIntent::SetTrackMonitorMode {
                track_id,
                mode: monitor_modes[monitor_index.min(monitor_modes.len() - 1)],
            });
        }
        state.shell.combo_states.insert(
            "info.track.monitor".to_owned(),
            (monitor_index, monitor_open),
        );
        if track.io.monitor == notwig_core::MonitorMode::LowLatency {
            ui.label_with_style(
                if audio_settings.current.low_latency_monitoring {
                    "Runs through the track chain at the device block size and bypasses groups, sends, and master processing."
                } else {
                    "With high block project rendering off, Low Latency behaves like Enabled."
                },
                muted(theme),
            );
        }
    }
    if let Some(chain) = doc.chains.get(&track.main_chain).cloned() {
        ui.separator();
        ui.label_with_style("DEVICES", muted(theme));
        if chain.devices.is_empty() {
            ui.label_with_style("No devices on this track.", muted(theme));
        }
        let mut latency_samples = 0u32;
        for device_id in &chain.devices {
            let Some(device) = doc.devices.get(device_id) else {
                continue;
            };
            if let Some(spec) = registry.resolve_latest(&device.type_id) {
                latency_samples = latency_samples.saturating_add(spec.latency_samples);
            }
        }
        let additive = ui.input().command || ui.input().shift;
        ui_scope!(ui.column(2.0, Padding::ZERO), {
            for device_id in chain.devices.clone() {
                let Some(device) = doc.devices.get(&device_id) else {
                    continue;
                };
                let name = device
                    .name
                    .clone()
                    .unwrap_or_else(|| device.type_id.clone());
                let selected = state.timeline.selection.devices.contains(&device_id);
                let mut row = ui.stack(Padding::symmetric(4.0, 2.0));
                let row_width = 200.0;
                row.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, vec2(row_width, 20.0)),
                    if selected {
                        theme.accent_dim
                    } else {
                        theme.panel
                    },
                    2.0,
                );
                let mut power = row.stack(Padding::ZERO);
                let power_size = vec2(16.0, 16.0);
                power.label_centered(
                    crate::shell::Icon::Power.glyph().to_string(),
                    UiTextStyle {
                        font: UiFont {
                            family: UiFontFamily::Name("Lucide".into()),
                            size: 11.0,
                        },
                        color: if device.active && !device.bypass {
                            theme.accent
                        } else {
                            theme.text_muted
                        },
                    },
                    power_size,
                );
                power.set_min_size(power_size);
                let power_response =
                    row.add_with_response(power, format!("info.device.bypass.{device_id}"));
                row.label_with_style(
                    name,
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: if device.active && !device.bypass {
                            theme.text
                        } else {
                            theme.text_muted
                        },
                    },
                );
                row.set_min_size(vec2(row_width, 20.0));
                let row_response =
                    ui.add_with_response(row, format!("info.device.select.{device_id}"));
                if power_response.pressed() {
                    state.emit(crate::shell::intent::UiIntent::SetDeviceBypass {
                        device_id,
                        bypass: !device.bypass,
                    });
                } else if row_response.pressed() {
                    state
                        .timeline
                        .selection
                        .select_device(device_id, track_id, additive);
                }
            }
        });
        if latency_samples > 0 {
            let seconds = f64::from(latency_samples) / f64::from(doc.meta.sample_rate.0.max(1));
            ui.label_with_style(
                format!(
                    "Chain latency {latency_samples} samples · {:.2} ms",
                    seconds * 1000.0
                ),
                muted(theme),
            );
        }
        ui.separator();
    }
    ui_scope!(ui.row(4.0, Padding::ZERO), {
        let mut record = ui.stack(Padding::ZERO);
        let record_size = vec2(34.0, 24.0);
        record.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, record_size),
            if track.record_armed {
                UiColor::rgb(150, 48, 48)
            } else {
                theme.grid
            },
            3.0,
        );
        record.label_centered(
            crate::shell::Icon::Record.glyph().to_string(),
            UiTextStyle {
                font: UiFont {
                    family: UiFontFamily::Name("Lucide".into()),
                    size: 14.0,
                },
                color: UiColor::rgb(231, 91, 82),
            },
            record_size,
        );
        record.set_min_size(record_size);
        let record_response = ui.add_with_response(record, "sidebar-record");
        if record_response.pressed() {
            state.emit(crate::shell::intent::UiIntent::SetTrackRecordArm {
                track_id,
                armed: !track.record_armed,
            });
        }
        notwig_ui::widgets::tooltip(
            ui,
            &record_response,
            if track.record_armed {
                "Disarm recording"
            } else {
                "Arm for recording"
            },
        );
        for (id, label, active, color, tooltip_text) in [
            (
                "info.solo",
                "S",
                track.mixer.solo,
                theme.accent,
                "Solo track",
            ),
            (
                "info.mute",
                "M",
                track.mixer.mute,
                theme.playhead,
                "Mute track",
            ),
        ] {
            let mut chip = ui.stack(Padding::ZERO);
            let chip_size = vec2(30.0, 22.0);
            chip.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, chip_size),
                if active { color } else { theme.grid },
                3.0,
            );
            chip.label_centered(
                label,
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: if active {
                        theme.panel
                    } else {
                        theme.text_muted
                    },
                },
                chip_size,
            );
            chip.set_min_size(chip_size);
            let response = ui.add_with_response(chip, id);
            if response.pressed() {
                if id == "info.mute" {
                    state.emit(crate::shell::intent::UiIntent::SetTrackMixer {
                        track_id,
                        volume_db: None,
                        pan: None,
                        mute: Some(!track.mixer.mute),
                        solo: None,
                    });
                } else {
                    state.emit(crate::shell::intent::UiIntent::SetTrackMixer {
                        track_id,
                        volume_db: None,
                        pan: None,
                        mute: None,
                        solo: Some(!track.mixer.solo),
                    });
                }
            }
            notwig_ui::widgets::tooltip(ui, &response, tooltip_text);
        }
    });
    let mut pan = track.mixer.pan.0;
    let pan_response = notwig_ui::widgets::pan_slider(ui, "info.pan", &mut pan, 200.0);
    if pan_response.dragged() || pan_response.pressed() {
        state.emit(crate::shell::intent::UiIntent::SetTrackMixer {
            track_id,
            volume_db: None,
            pan: Some(notwig_core::Pan(pan)),
            mute: None,
            solo: None,
        });
    }
    ui.label_with_style(format!("Pan {pan:.2}"), muted(theme));
    let meter = meters.meters.get(&track_id).copied().unwrap_or_default();
    let peak = meter.peak_l.max(meter.peak_r).max(0.0);
    let held_peak = state.record_peak(track_id, peak);
    let held_db = if held_peak > 1e-6 {
        20.0 * held_peak.log10()
    } else {
        f32::NEG_INFINITY
    };
    let mut peak_chip = ui.stack(Padding::ZERO);
    peak_chip.label_left_centered(
        if held_db.is_finite() {
            format!("{held_db:+.1}")
        } else {
            "-inf".into()
        },
        UiTextStyle {
            font: UiFont::monospace(10.0),
            color: if held_db >= 0.0 {
                UiColor::rgb(224, 80, 66)
            } else {
                theme.text_muted
            },
        },
        vec2(200.0, 14.0),
    );
    peak_chip.set_min_size(vec2(200.0, 14.0));
    let peak_response = ui.add_with_response(peak_chip, "sidebar-peak");
    if peak_response.pressed() {
        state.reset_peak(track_id);
    }
    notwig_ui::widgets::tooltip(ui, &peak_response, "Peak since reset (click to reset)");
    let mut volume = track.mixer.volume_db.0;
    let mut fader_row = ui.row(8.0, Padding::ZERO);
    ui_scope!(fader_row.column(0.0, Padding::ZERO), {
        for label in ["0", "6", "12", "18", "24", "30", "36", "48", "∞"] {
            ui.label_with_style(
                label,
                UiTextStyle {
                    font: UiFont::monospace(8.0),
                    color: theme.text_muted,
                },
            );
        }
    });
    let meter_size = vec2(24.0, 210.0);
    let mut meter_stack = fader_row.stack(Padding::ZERO);
    meter_stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, meter_size),
        theme.extreme_bg,
        2.0,
    );
    for (channel, peak) in [meter.peak_l, meter.peak_r].into_iter().enumerate() {
        let db = 20.0 * peak.max(1e-6).log10();
        let ratio = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
        let height = ratio * (meter_size.y - 4.0);
        let x = 3.0 + channel as f32 * 10.0;
        for (from, to, color) in [
            (0.0, 0.25, UiColor::rgb(224, 80, 66)),
            (0.25, 0.75, UiColor::rgb(218, 165, 61)),
            (0.75, 1.0, UiColor::rgb(91, 196, 88)),
        ] {
            let segment = Rect::from_min_max(
                Pos2::new(x, meter_size.y - 2.0 - height * (1.0 - from)),
                Pos2::new(x + 7.0, meter_size.y - 2.0 - height * (1.0 - to)),
            );
            meter_stack.paint_rect_filled(segment, color, 1.0);
        }
    }
    meter_stack.set_min_size(meter_size);
    fader_row.add(meter_stack);
    let mut fader = fader_row.column(2.0, Padding::ZERO);
    let volume_response =
        notwig_ui::widgets::fader(&mut fader, "info.volume", &mut volume, -60.0, 6.0, 210.0);
    fader.label_with_style(format!("{volume:.1} dB"), muted(theme));
    fader_row.add(fader);
    ui.add(fader_row);
    if volume_response.dragged() || volume_response.pressed() {
        state.emit(crate::shell::intent::UiIntent::SetTrackMixer {
            track_id,
            volume_db: Some(notwig_core::Db(volume)),
            pan: None,
            mute: None,
            solo: None,
        });
    }
}

fn device_content(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    registry: &DeviceRegistry,
    theme: Theme,
    device_id: notwig_core::DeviceId,
) {
    let Some(device) = doc.devices.get(&device_id).cloned() else {
        return;
    };
    let selected_devices = state
        .timeline
        .selection
        .devices
        .iter()
        .copied()
        .collect::<Vec<_>>();
    ui.label_with_style(
        if selected_devices.len() > 1 {
            "DEVICES"
        } else {
            "DEVICE"
        },
        muted(theme),
    );
    if selected_devices.len() > 1 {
        ui.label_with_style(
            format!("{} devices selected", selected_devices.len()),
            muted(theme),
        );
        ui_scope!(ui.column(2.0, Padding::ZERO), {
            for id in selected_devices {
                let Some(other) = doc.devices.get(&id) else {
                    continue;
                };
                let name = other.name.clone().unwrap_or_else(|| other.type_id.clone());
                let label = if id == device_id {
                    format!("> {name}")
                } else {
                    name
                };
                let additive = ui.input().command || ui.input().shift;
                if ui
                    .button_with_id(format!("info.device.primary.{id}"), label)
                    .pressed()
                {
                    if let Some(track) = state.timeline.selection.primary_track() {
                        state.timeline.selection.select_device(id, track, additive);
                    }
                }
            }
        });
        ui.separator();
    }
    ui_scope!(ui.row(6.0, Padding::ZERO), {
        let mut power = ui.stack(Padding::ZERO);
        let power_size = vec2(26.0, 22.0);
        power.paint_rect(
            Rect::from_min_size(Pos2::ZERO, power_size),
            Some(if device.bypass {
                theme.panel
            } else {
                theme.accent_dim
            }),
            Some((theme.grid, 1.0)),
            3.0,
        );
        power.label_centered(
            crate::shell::Icon::Power.glyph().to_string(),
            UiTextStyle {
                font: UiFont {
                    family: UiFontFamily::Name("Lucide".into()),
                    size: 13.0,
                },
                color: if device.bypass {
                    theme.text_muted
                } else {
                    theme.accent
                },
            },
            power_size,
        );
        power.set_min_size(power_size);
        let power_response = ui.add_with_response(power, "info.device.bypass");
        if power_response.pressed() {
            state.emit(crate::shell::intent::UiIntent::SetDeviceBypass {
                device_id,
                bypass: !device.bypass,
            });
        }
        notwig_ui::widgets::tooltip(
            ui,
            &power_response,
            if device.bypass {
                "Enable device"
            } else {
                "Bypass device"
            },
        );
        ui_scope!(ui.column(2.0, Padding::ZERO), {
            ui.label_with_style(
                device
                    .name
                    .clone()
                    .unwrap_or_else(|| device.type_id.clone()),
                UiTextStyle {
                    font: UiFont::proportional(15.0),
                    color: theme.text,
                },
            );
            ui.label_with_style(
                device.type_id.clone(),
                UiTextStyle {
                    font: UiFont::monospace(9.0),
                    color: theme.text_muted,
                },
            );
        });
    });
    let enabled = device.active && !device.bypass;
    ui.label_with_style(
        if !device.active {
            "Deactivated"
        } else if device.bypass {
            "Disabled (bypassed)"
        } else {
            "Enabled"
        },
        UiTextStyle {
            font: UiFont::proportional(11.0),
            color: if enabled {
                theme.accent
            } else {
                theme.text_muted
            },
        },
    );
    ui.separator();

    let Some(spec) = registry.resolve_latest(&device.type_id).cloned() else {
        return;
    };
    if device.type_id == notwig_core::dsp::stock::EQ_TYPE_ID {
        ui.separator();
        ui.label_with_style("EQ bands", muted(theme));
        ui_scope!(ui.row(6.0, Padding::ZERO), {
            let band_labels = ["1", "2", "3", "4"];
            let (mut band_index, mut band_open) = state
                .shell
                .combo_states
                .get("info.eq.band")
                .copied()
                .unwrap_or((0, false));
            let _ = teilbar_ui::widgets::combo_box_sized(
                ui,
                "info.eq.band",
                &mut band_index,
                &mut band_open,
                &band_labels,
                42.0,
            );
            state
                .shell
                .combo_states
                .insert("info.eq.band".to_owned(), (band_index, band_open));
            let type_labels = ["Bell", "Low Shelf", "High Shelf", "High Pass", "Low Pass"];
            let type_param = notwig_core::dsp::stock::band_param(band_index, 1);
            let type_index = match device.param_values.get(&type_param) {
                Some(notwig_core::ParamValue::EnumIndex(value)) => *value as usize,
                Some(notwig_core::ParamValue::I64(value)) => *value as usize,
                _ => 0,
            };
            let mut type_value = type_index.min(type_labels.len() - 1);
            let mut type_open = false;
            let _ = teilbar_ui::widgets::combo_box_sized(
                ui,
                format!("info.eq.type.{}", device.id),
                &mut type_value,
                &mut type_open,
                &type_labels,
                92.0,
            );
            if type_value != type_index {
                state.emit(crate::shell::intent::UiIntent::SetParam {
                    device_id: device.id,
                    param_id: type_param,
                    value: notwig_core::ParamValue::EnumIndex(type_value as u32),
                });
            }
        });
        ui_scope!(ui.column(4.0, Padding::ZERO), {
            for pair in [[0usize, 1], [2, 3]] {
                ui_scope!(ui.row(4.0, Padding::ZERO), {
                    for band in pair {
                        let enabled = match device
                            .param_values
                            .get(&notwig_core::dsp::stock::band_param(band, 0))
                        {
                            Some(notwig_core::ParamValue::Bool(value)) => *value,
                            _ => false,
                        };
                        let type_index = match device
                            .param_values
                            .get(&notwig_core::dsp::stock::band_param(band, 1))
                        {
                            Some(notwig_core::ParamValue::EnumIndex(value)) => *value,
                            Some(notwig_core::ParamValue::I64(value)) => *value as u32,
                            _ => 0,
                        };
                        let value_of = |offset| {
                            device
                                .param_values
                                .get(&notwig_core::dsp::stock::band_param(band, offset))
                                .and_then(notwig_core::ParamValue::as_f64)
                                .unwrap_or(0.0)
                        };
                        let freq = value_of(2);
                        let gain = value_of(3);
                        let q = value_of(4);
                        let mut card = ui.stack(Padding::same(3.0));
                        let size = vec2(112.0, 52.0);
                        let selected = state
                            .editors
                            .last_touched_param
                            .get(&device_id)
                            .is_some_and(|param| {
                                *param == notwig_core::dsp::stock::band_param(band, 0)
                            });
                        card.paint_rect(
                            Rect::from_min_size(Pos2::ZERO, size),
                            Some(if selected {
                                theme.accent_dim
                            } else {
                                theme.panel
                            }),
                            Some((if selected { theme.accent } else { theme.grid }, 1.0)),
                            4.0,
                        );
                        card.label_with_style(
                            format!(
                                "B{} · T{} · {}",
                                band + 1,
                                type_index,
                                if enabled { "ON" } else { "OFF" }
                            ),
                            UiTextStyle {
                                font: UiFont::proportional(9.0),
                                color: if enabled {
                                    theme.text
                                } else {
                                    theme.text_muted
                                },
                            },
                        );
                        card.label_with_style(
                            format!(
                                "{} · {} · Q {q:.2}",
                                crate::shell::format_param(notwig_core::dsp::Unit::Hertz, freq),
                                crate::shell::format_param(notwig_core::dsp::Unit::Decibels, gain)
                            ),
                            UiTextStyle {
                                font: UiFont::proportional(8.0),
                                color: theme.text_muted,
                            },
                        );
                        card.set_min_size(size);
                        let response = ui.add_with_response(card, format!("info.eq.band.{band}"));
                        if response.pressed() {
                            let param = notwig_core::dsp::stock::band_param(band, 0);
                            state.editors.last_touched_param.insert(device_id, param);
                            state.emit(crate::shell::intent::UiIntent::SetParam {
                                device_id,
                                param_id: param,
                                value: notwig_core::ParamValue::Bool(!enabled),
                            });
                        }
                    }
                });
            }
        });

        ui_scope!(ui.row(4.0, Padding::ZERO), {
            if ui
                .button_with_id(
                    "info.eq.spectrum",
                    if state.analyzer.open {
                        "Spectrum Analyzer ▾"
                    } else {
                        "Spectrum Analyzer ▸"
                    },
                )
                .pressed()
            {
                state.analyzer.open = !state.analyzer.open;
            }
        });
        if state.analyzer.open {
            ui_scope!(ui.row(4.0, Padding::ZERO), {
                if ui
                    .button_with_id(
                        "info.eq.pre",
                        if state.analyzer.pre { "> Pre" } else { "Pre" },
                    )
                    .pressed()
                {
                    state.analyzer.pre = !state.analyzer.pre;
                }
                if ui
                    .button_with_id(
                        "info.eq.post",
                        if state.analyzer.post {
                            "> Post"
                        } else {
                            "Post"
                        },
                    )
                    .pressed()
                {
                    state.analyzer.post = !state.analyzer.post;
                }
            });
            ui_scope!(ui.row(4.0, Padding::ZERO), {
                let resolution_labels = ["Low", "Medium", "High"];
                let (mut resolution, mut resolution_open) = state
                    .shell
                    .combo_states
                    .get("info.analyzer.resolution")
                    .copied()
                    .unwrap_or((state.analyzer.resolution.min(2), false));
                ui.label_with_style("Resolution", muted(theme));
                let _ = teilbar_ui::widgets::combo_box_sized(
                    ui,
                    "info.analyzer.resolution",
                    &mut resolution,
                    &mut resolution_open,
                    &resolution_labels,
                    72.0,
                );
                if resolution != state.analyzer.resolution.min(2) {
                    state.analyzer.resolution = resolution;
                }
                state.shell.combo_states.insert(
                    "info.analyzer.resolution".to_owned(),
                    (resolution, resolution_open),
                );
                let speed_labels = ["Slow", "Medium", "Fast"];
                let (mut speed, mut speed_open) = state
                    .shell
                    .combo_states
                    .get("info.analyzer.speed")
                    .copied()
                    .unwrap_or((state.analyzer.speed.min(2), false));
                ui.label_with_style("Speed", muted(theme));
                let _ = teilbar_ui::widgets::combo_box_sized(
                    ui,
                    "info.analyzer.speed",
                    &mut speed,
                    &mut speed_open,
                    &speed_labels,
                    72.0,
                );
                if speed != state.analyzer.speed.min(2) {
                    state.analyzer.speed = speed;
                }
                state
                    .shell
                    .combo_states
                    .insert("info.analyzer.speed".to_owned(), (speed, speed_open));
                if ui
                    .button_with_id("info.eq.tilt", format!("Tilt {:.1}", state.analyzer.tilt))
                    .pressed()
                {
                    state.analyzer.tilt = (state.analyzer.tilt * -1.5).clamp(-12.0, 12.0);
                }
            });
            ui.label_with_style(
                format!(
                    "Range {:.0}…{:.0} dB",
                    state.analyzer.range.0, state.analyzer.range.1
                ),
                muted(theme),
            );
        }
    } else {
        ui.separator();
        ui.label_with_style("Parameters", muted(theme));
        ui_scope!(ui.column(2.0, Padding::ZERO), {
            for param in spec.params.iter().take(12) {
                let value = device
                    .param_values
                    .get(&param.id)
                    .and_then(notwig_core::ParamValue::as_f64)
                    .unwrap_or_else(|| param.default.as_f64().unwrap_or_default());
                ui_scope!(ui.row(4.0, Padding::ZERO), {
                    ui.label_with_style(
                        param.name.clone(),
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text,
                        },
                    );
                    ui.spacer(vec2(28.0, 0.0));
                    ui.label_with_style(
                        crate::shell::format_param(param.unit, value),
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text_muted,
                        },
                    );
                });
            }
        });
    }
}

fn clip_content(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    theme: Theme,
    clip_id: notwig_core::ClipId,
) {
    let Some(clip) = doc.arranger.clips.get(&clip_id).cloned() else {
        return;
    };
    let selected = state.timeline.selection.clips.len();
    if selected > 1 {
        ui.label_with_style(format!("{selected} clips selected"), muted(theme));
    }
    let payload_label = match &clip.payload {
        notwig_core::ClipPayload::Audio(_) => "AUDIO CLIP",
        notwig_core::ClipPayload::Midi(_) => "MIDI CLIP",
    };
    ui_scope!(ui.row(6.0, Padding::ZERO), {
        ui.label_with_style(
            payload_label,
            UiTextStyle {
                font: UiFont::proportional(14.0),
                color: if clip.muted {
                    theme.text_muted
                } else {
                    theme.text
                },
            },
        );
        let mut power = ui.stack(Padding::ZERO);
        let power_size = vec2(26.0, 22.0);
        power.paint_rect(
            Rect::from_min_size(Pos2::ZERO, power_size),
            Some(if clip.muted {
                theme.panel
            } else {
                theme.accent_dim
            }),
            Some((theme.grid, 1.0)),
            3.0,
        );
        power.label_centered(
            crate::shell::Icon::Power.glyph().to_string(),
            UiTextStyle {
                font: UiFont {
                    family: UiFontFamily::Name("Lucide".into()),
                    size: 13.0,
                },
                color: if clip.muted {
                    theme.text_muted
                } else {
                    theme.accent
                },
            },
            power_size,
        );
        power.set_min_size(power_size);
        let power_response = ui.add_with_response(power, "info.clip.muted");
        if power_response.pressed() {
            state.emit(crate::shell::intent::UiIntent::SetClipMuted {
                clip_id,
                muted: !clip.muted,
            });
        }
        notwig_ui::widgets::tooltip(
            ui,
            &power_response,
            if clip.muted {
                "Activate clip"
            } else {
                "Deactivate clip"
            },
        );
    });
    let mut name = clip.name.clone().unwrap_or_default();
    notwig_ui::widgets::text_edit_hint(ui, "info.clip.name", &mut name, "Clip name");
    let next_name = if name.is_empty() { None } else { Some(name) };
    if next_name != clip.name {
        state.emit(crate::shell::intent::UiIntent::RenameClip {
            clip_id,
            name: next_name.unwrap_or_default(),
        });
    }

    let minimum = notwig_core::TimeMus::new(1, 16);
    let mut start = clip.range.start.as_f64();
    let mut end = clip.range.end.as_f64();
    let mut length = (end - start).max(minimum.as_f64());
    let mut fields = ui.column(2.0, Padding::ZERO);
    let start_response =
        notwig_ui::widgets::drag_value(&mut fields, "info.clip.start", &mut start, 0.01);
    let end_response = notwig_ui::widgets::drag_value(&mut fields, "info.clip.end", &mut end, 0.01);
    let length_response =
        notwig_ui::widgets::drag_value(&mut fields, "info.clip.length", &mut length, 0.01);
    ui.add(fields);
    if start_response.dragged() || end_response.dragged() || length_response.dragged() {
        let new_start = start.max(0.0);
        let mut new_end = end;
        if length_response.dragged() {
            new_end = new_start + length.max(minimum.as_f64());
        }
        new_end = new_end.max(new_start + minimum.as_f64()).max(0.0);
        let new_start = new_start.min(new_end - minimum.as_f64()).max(0.0);
        if let Ok(range) = notwig_core::RangeMus::new(
            crate::shell::beats_to_time(new_start),
            crate::shell::beats_to_time(new_end),
        ) {
            state.emit(crate::shell::intent::UiIntent::SetClipRange { clip_id, range });
        }
    }
    ui.label_with_style(
        format!(
            "Start {} · End {} · Length {}",
            format_beats(clip.range.start, doc),
            format_beats(clip.range.end, doc),
            format_beats(clip.range.length(), doc)
        ),
        muted(theme),
    );

    ui_scope!(ui.horizontal_wrapped(2.0, Padding::ZERO), {
        for (index, color) in TRACK_COLORS.into_iter().enumerate() {
            let ui_color = UiColor::rgb(color[0], color[1], color[2]);
            let shown = clip.color.is_some_and(|current| {
                current.r == color[0] && current.g == color[1] && current.b == color[2]
            });
            let mut swatch = ui.stack(Padding::ZERO);
            let size = vec2(18.0, 16.0);
            swatch.paint_rect(
                Rect::from_min_size(Pos2::ZERO, size),
                Some(ui_color),
                if shown {
                    Some((UiColor::rgb(255, 255, 255), 2.0))
                } else {
                    None
                },
                2.0,
            );
            swatch.set_min_size(size);
            if ui
                .add_with_response(swatch, format!("info.clip.color.{index}"))
                .pressed()
            {
                state.emit(crate::shell::intent::UiIntent::SetClipColor {
                    clip_id,
                    color: Some(notwig_ext_core::Color {
                        r: color[0],
                        g: color[1],
                        b: color[2],
                        a: 255,
                    }),
                });
            }
        }
        let inherit_shown = clip.color.is_none();
        let mut inherit = ui.stack(Padding::ZERO);
        inherit.paint_rect(
            Rect::from_min_size(Pos2::ZERO, vec2(18.0, 16.0)),
            Some(UiColor::rgb(22, 24, 29)),
            if inherit_shown {
                Some((UiColor::rgb(255, 255, 255), 2.0))
            } else {
                None
            },
            2.0,
        );
        inherit.set_min_size(vec2(18.0, 16.0));
        if ui
            .add_with_response(inherit, "info.clip.color.clear")
            .pressed()
        {
            state.emit(crate::shell::intent::UiIntent::SetClipColor {
                clip_id,
                color: None,
            });
        }
    });

    if let notwig_core::ClipPayload::Audio(audio) = &clip.payload {
        let mut gain = audio.gain_db.0;
        let response =
            notwig_ui::widgets::slider(ui, "info.clip.gain", &mut gain, -48.0, 12.0, 200.0);
        if response.dragged() || response.pressed() {
            state.emit(crate::shell::intent::UiIntent::SetClipGain {
                clip_id,
                gain_db: notwig_core::Db(gain),
            });
        }
        ui.label_with_style(format!("Gain {gain:.1} dB"), muted(theme));
        let rate = f64::from(doc.meta.sample_rate.0.max(1));
        let source_seconds = (audio
            .source_end_sample
            .saturating_sub(audio.source_start_sample)) as f64
            / rate;
        let fade_in = audio.fade_in_samples as f64 / rate;
        let fade_out = audio.fade_out_samples as f64 / rate;
        ui.label_with_style(
            format!(
                "Source {source_seconds:.2} s · fade in {fade_in:.2} s · fade out {fade_out:.2} s"
            ),
            muted(theme),
        );
        ui.label_with_style(format!("{} slice(s)", audio.slices.len()), muted(theme));
    }
    if let notwig_core::ClipPayload::Midi(midi) = &clip.payload {
        ui.label_with_style(format!("{} note(s)", midi.notes.len()), muted(theme));
    }
    ui.separator();
    ui_scope!(ui.row(6.0, Padding::ZERO), {
        if ui
            .button_with_id("info.clip.duplicate", "Duplicate")
            .pressed()
        {
            state.emit(crate::shell::intent::UiIntent::DuplicateClip { clip_id });
        }
        if ui.button_with_id("info.clip.delete", "Delete").pressed() {
            state.emit(crate::shell::intent::UiIntent::DeleteClip(clip_id));
        }
    });
}

fn time_content(
    ui: &mut UiBuilder,
    doc: &ProjectDoc,
    theme: Theme,
    time: &notwig_core::selection::TimeSelection,
) {
    ui.label_with_style("TIME SELECTION", muted(theme));
    for (label, value) in [
        ("Start", format_beats(time.range.start, doc)),
        ("End", format_beats(time.range.end, doc)),
        ("Length", format_beats(time.range.length(), doc)),
    ] {
        ui_scope!(ui.row(6.0, Padding::ZERO), {
            ui.label_with_style(label, muted(theme));
            ui.label_with_style(
                value,
                UiTextStyle {
                    font: UiFont::proportional(11.0),
                    color: theme.text,
                },
            );
        });
    }
    ui.separator();
    ui.label_with_style(format!("{} lane(s)", time.tracks.len()), muted(theme));
    for id in time.tracks.iter() {
        if let Some(track) = doc.tracks.get(id) {
            ui_scope!(ui.row(6.0, Padding::ZERO), {
                ui.label_with_style(
                    track.name.clone(),
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text,
                    },
                );
                ui.label_with_style(
                    track.kind.name().to_uppercase(),
                    UiTextStyle {
                        font: UiFont::monospace(9.0),
                        color: theme.text_muted,
                    },
                );
            });
        }
    }
}

fn format_beats(time: notwig_core::TimeMus, doc: &notwig_core::ProjectDoc) -> String {
    notwig_ui::shell_widgets::format_beats(time, doc.meta.bar_length(), doc.meta.beat_length())
}
