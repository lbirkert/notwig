use crate::shell::intent::UiIntent;
use crate::state::{AppUiState, AudioSettingsView, EngineView};
use egui::emath::{Pos2, Rect, Vec2, vec2};
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;

// Builder-based shell region helpers inlined into the root extension.

pub const APP_BAR_HEIGHT: f32 = 28.0;
pub const TOP_BAR_HEIGHT: f32 = 34.0;
pub const STATUS_BAR_HEIGHT: f32 = 40.0;
pub const AUDIO_EDITOR_HEIGHT: f32 = 200.0;
pub const MIDI_EDITOR_HEIGHT: f32 = 200.0;
pub const AUTOMATION_EDITOR_HEIGHT: f32 = 200.0;
pub const DEVICE_EDITOR_HEIGHT: f32 = 240.0;
pub const EXTENSION_PANEL_HEIGHT: f32 = 300.0;

/// Width of the builder sidebar.
pub const SIDEBAR_WIDTH: f32 = 250.0;
/// Height of the builder chrome above the body.
pub const SHELL_TOP_HEIGHT: f32 = APP_BAR_HEIGHT + TOP_BAR_HEIGHT;
/// Height of the builder chrome below the body.
pub const SHELL_BOTTOM_HEIGHT: f32 = STATUS_BAR_HEIGHT;

pub(crate) fn panel_child(
    ui: &mut UiBuilder,
    rect: Rect,
    fill: UiColor,
    stroke: UiColor,
) -> UiBuilder {
    let mut panel = ui.child_at(rect);
    let background = Rect::from_min_size(Pos2::ZERO, rect.size());
    panel.paint_rect_filled(background, fill, 4.0);
    panel.paint_rect_stroke(background, stroke, 1.0, 4.0);
    panel
}

#[derive(Clone, Copy)]
pub(crate) enum OverlayAnchor {
    RightTop,
    CenterTop,
}

pub(crate) fn anchored_rect(
    screen: Rect,
    size: Vec2,
    anchor: OverlayAnchor,
    offset_y: f32,
) -> Rect {
    let x = match anchor {
        OverlayAnchor::RightTop => screen.right() - size.x - 12.0,
        OverlayAnchor::CenterTop => screen.center().x - size.x * 0.5,
    };
    Rect::from_min_size(Pos2::new(x, screen.top() + offset_y), size)
}

pub(crate) fn overlays(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    engine: &EngineView,
    audio_settings: &AudioSettingsView,
) {
    let theme = notwig_ui::Theme::default();
    let screen = ui.clip_rect();
    let time = ui.input().time;
    state.state.expire_notifications(time);

    let mut offset = if state.render_progress.is_some() {
        118.0
    } else {
        12.0
    };
    let notes = state.state.notifications.clone();
    for (index, note) in notes.iter().enumerate() {
        let color = match note.kind {
            crate::state::NotificationKind::Info => theme.text_muted,
            crate::state::NotificationKind::Warning => theme.accent,
            crate::state::NotificationKind::Error => UiColor::rgb(240, 120, 110),
        };
        let has_bar = note.progress.is_some() || note.indeterminate;
        let height = if has_bar { 56.0 } else { 40.0 };
        let rect = anchored_rect(screen, vec2(300.0, height), OverlayAnchor::RightTop, offset);
        offset += height + 6.0;
        let mut panel = panel_child(ui, rect, theme.panel_light, color);
        ui_scope!(panel.column(4.0, Padding::symmetric(10.0, 8.0)), {
            ui_scope!(panel.row(8.0, Padding::ZERO), {
                panel.label_with_style(
                    note.message.clone(),
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color,
                    },
                );
                if panel
                    .button_with_id(format!("notification.{index}.dismiss"), "x")
                    .pressed()
                {
                    state.state.remove_notification(index);
                }
            });
            if has_bar {
                let bar_size = vec2(278.0, 4.0);
                ui_scope!(panel.stack(Padding::ZERO), {
                    panel.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, bar_size),
                        theme.grid,
                        2.0,
                    );
                    if note.indeterminate {
                        let time = ui.input().time as f32;
                        let travel = bar_size.x - 56.0;
                        let x = (time * 0.12).fract() * travel;
                        panel.paint_rect_filled(
                            Rect::from_min_size(Pos2::new(x, 0.0), vec2(56.0, 4.0)),
                            theme.accent,
                            2.0,
                        );
                    } else if let Some(progress) = note.progress {
                        panel.paint_rect_filled(
                            Rect::from_min_size(
                                Pos2::ZERO,
                                vec2(bar_size.x * progress.clamp(0.0, 1.0), 4.0),
                            ),
                            theme.accent,
                            2.0,
                        );
                    }
                });
            }
        });
        ui.overlay(panel, rect);
    }

    if let Some(progress) = state.render_progress {
        let rect = anchored_rect(screen, vec2(260.0, 84.0), OverlayAnchor::RightTop, 12.0);
        let mut panel = panel_child(ui, rect, theme.panel_light, theme.grid_strong);
        ui_scope!(panel.column(6.0, Padding::same(10.0)), {
            panel.label_with_style(
                format!(
                    "Rendering mixdown · {:.0}%",
                    progress.clamp(0.0, 1.0) * 100.0
                ),
                UiTextStyle {
                    font: UiFont::proportional(13.0),
                    color: theme.text,
                },
            );
            ui_scope!(panel.stack(Padding::ZERO), {
                let bar_size = vec2(240.0, 8.0);
                panel.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, bar_size), theme.grid, 4.0);
                panel.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, vec2(240.0 * progress.clamp(0.0, 1.0), 8.0)),
                    theme.accent,
                    4.0,
                );
                panel.set_min_size(bar_size);
            });
            if panel
                .button_with_id("overlay.cancel-render", "Cancel")
                .pressed()
            {
                state.emit(UiIntent::CancelRender);
            }
        });
        ui.overlay(panel, rect);
    }

    if engine.engine_crashed {
        let rect = anchored_rect(screen, vec2(600.0, 44.0), OverlayAnchor::CenterTop, 54.0);
        let mut panel = panel_child(
            ui,
            rect,
            UiColor::rgb(58, 26, 28),
            UiColor::rgb(240, 120, 110),
        );
        ui_scope!(panel.row(10.0, Padding::symmetric(14.0, 10.0)), {
            panel.label_with_style(
                "The audio engine crashed. Playback is stopped to protect the app.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: UiColor::rgb(255, 200, 195),
                },
            );
            if panel
                .button_with_id("overlay.restart-engine", "Restart engine")
                .pressed()
            {
                state.emit(UiIntent::RestartAudioEngine);
            }
        });
        ui.overlay(panel, rect);
    }

    if engine.audio_device_lost {
        let rect = anchored_rect(screen, vec2(640.0, 92.0), OverlayAnchor::CenterTop, 54.0);
        let mut panel = panel_child(
            ui,
            rect,
            UiColor::rgb(58, 48, 24),
            UiColor::rgb(238, 196, 96),
        );
        ui_scope!(panel.column(4.0, Padding::symmetric(14.0, 10.0)), {
            panel.label_with_style(
                engine
                    .audio_device_lost_message
                    .as_deref()
                    .unwrap_or("The audio output device is unavailable."),
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: UiColor::rgb(255, 232, 178),
                },
            );
            panel.label_with_style(
            "Playback is paused. Reconnect the device or choose another output in Audio Settings.",
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: UiColor::rgb(238, 196, 96),
            },
        );
            ui_scope!(panel.row(8.0, Padding::ZERO), {
                if panel
                    .button_with_id("overlay.retry-audio", "Retry now")
                    .pressed()
                {
                    state.emit(UiIntent::RestartAudioEngine);
                }
                if panel
                    .button_with_id("overlay.audio-settings", "Audio settings")
                    .pressed()
                {
                    state.open_settings(audio_settings);
                }
            });
        });
        ui.overlay(panel, rect);
    }
}

pub(crate) fn debug_viewer(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    trace: &[crate::teilbar_ext::ExtensionCallEntry],
) {
    if !state.debug_viewer_open {
        return;
    }
    let theme = notwig_ui::Theme::default();
    let screen = ui.clip_rect();
    let size = vec2(420.0, (screen.height() - 24.0).clamp(180.0, 640.0));
    let list_height = (size.y - 108.0).max(80.0);
    let rect = Rect::from_min_size(
        Pos2::new(screen.right() - size.x - 12.0, screen.top() + 12.0),
        size,
    );
    let mut panel = panel_child(ui, rect, theme.panel_light, theme.grid_strong);
    ui_scope!(panel.column(2.0, Padding::same(8.0)), {
        panel.label_with_style(
            "DEBUG VIEWER",
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: theme.text,
            },
        );
        panel.label_with_style(
            format!("FPS        {:>7.1}", state.fps),
            UiTextStyle {
                font: UiFont::monospace(11.0),
                color: theme.text_muted,
            },
        );
        panel.label_with_style(
            format!("Frame      {:>7.2} ms", state.frame_time_ms),
            UiTextStyle {
                font: UiFont::monospace(11.0),
                color: theme.text_muted,
            },
        );
        panel.label_with_style(
            format!("UI jitter  {:>7.2} ms", state.frame_jitter_ms),
            UiTextStyle {
                font: UiFont::monospace(11.0),
                color: if state.frame_jitter_ms > 8.0 {
                    UiColor::rgb(238, 196, 96)
                } else {
                    theme.text_muted
                },
            },
        );
        let mut scroll = state.debug_scroll;
        notwig_ui::widgets::scroll_area(
            panel,
            "debug.viewer.scroll",
            &mut scroll,
            list_height,
            |list| {
                for entry in trace {
                    let indent = "  ".repeat(entry.depth);
                    let target = entry
                        .target
                        .split('#')
                        .next()
                        .unwrap_or(entry.target.as_str());
                    let call_id = format!("{target}.{}", entry.method);
                    let duration = entry.duration_us.map_or_else(
                        || "-".to_owned(),
                        |us| {
                            if us < 1_000 {
                                format!("{us} us")
                            } else {
                                format!("{:.2} ms", us as f64 / 1_000.0)
                            }
                        },
                    );
                    list.label_with_style(
                        format!("{indent}{call_id}  {duration}"),
                        UiTextStyle {
                            font: UiFont::monospace(10.0),
                            color: theme.text_muted,
                        },
                    );
                }
            },
        );
        state.debug_scroll = scroll;
        panel.label_with_style(
            "F1 to close",
            UiTextStyle {
                font: UiFont::proportional(10.0),
                color: theme.text_muted,
            },
        );
    });
    ui.overlay_with_layer(panel, rect, notwig_ui::ui_layout::UiLayer::Window);
}
