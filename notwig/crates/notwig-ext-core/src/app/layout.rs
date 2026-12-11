use crate::shell::{AppUiState, intent::UiIntent, ui_state::CoreUiState};
use egui::emath::{Pos2, Rect, Vec2, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;

// Builder-based shell region helpers inlined into the root extension.

pub const APP_BAR_HEIGHT: f32 = 28.0;
pub const TOP_BAR_HEIGHT: f32 = 28.0;
pub const TOP_GAP_HEIGHT: f32 = 10.0;
pub const STATUS_BAR_HEIGHT: f32 = 40.0;
pub const AUDIO_EDITOR_HEIGHT: f32 = 420.0;
pub const MIDI_EDITOR_HEIGHT: f32 = 440.0;
pub const AUTOMATION_EDITOR_HEIGHT: f32 = 300.0;
pub const DEVICE_EDITOR_HEIGHT: f32 = 260.0;
pub const EXTENSION_PANEL_HEIGHT: f32 = 300.0;

/// Width of the builder sidebar.
pub const SIDEBAR_WIDTH: f32 = 250.0;
/// Height of the builder chrome above the body.
pub const SHELL_TOP_HEIGHT: f32 = APP_BAR_HEIGHT + TOP_BAR_HEIGHT + TOP_GAP_HEIGHT;
/// Height of the builder chrome below the body.
pub const SHELL_BOTTOM_HEIGHT: f32 = STATUS_BAR_HEIGHT;

/// Calls a pane point directly with the frame context, falling back when there
/// is no runtime or the point fails.
pub(crate) fn draw_point<F>(
    cx: &notwig_ext_core::ExtensionContext,
    ui: UiBuilder,
    point: impl FnOnce(&notwig_ext_core::ExtensionContext, UiBuilder) -> F,
    fallback: impl FnOnce() -> UiBuilder,
) -> UiBuilder
where
    F: std::future::Future<Output = Result<UiBuilder, ExtensionError>>,
{
    notwig_ext_core::block_on(point(cx, ui)).unwrap_or_else(|_| fallback())
}

/// Shell region that draws the builder chrome and hosts the legacy body leaf.
/// Adds a child produced by another extension point.
///
/// Extensions are only ever reached through their trait handles, never through
/// a concrete implementation type.
pub(crate) fn add_point<F>(
    cx: &notwig_ext_core::ExtensionContext,
    ui: &mut UiBuilder,
    point: impl FnOnce(&notwig_ext_core::ExtensionContext, UiBuilder) -> F,
) where
    F: std::future::Future<Output = Result<UiBuilder, ExtensionError>>,
{
    if let Ok(child) = notwig_ext_core::block_on(point(cx, ui.child())) {
        ui.add(child);
    }
}

#[allow(dead_code)]
pub(crate) fn _keep_notwig_ui_type(_: &AppUiState) {}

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

pub(crate) fn overlays(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let theme = notwig_ui::Theme::default();
    let screen = state.ctx.screen_rect();
    state
        .ui
        .state
        .expire_notifications(state.ctx.input(|input| input.time));

    let mut offset = if state.ui.render_progress.is_some() {
        118.0
    } else {
        12.0
    };
    let notes = state.ui.state.notifications.clone();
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
        let mut column = panel.column(4.0, Padding::symmetric(10.0, 8.0));
        let mut row = column.row(8.0, Padding::ZERO);
        row.label_with_style(
            note.message.clone(),
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color,
            },
        );
        if row
            .button_with_id(format!("notification.{index}.dismiss"), "x")
            .pressed()
        {
            state.ui.state.remove_notification(index);
        }
        column.add(row);
        if has_bar {
            let bar_size = vec2(278.0, 4.0);
            let mut bar = column.stack(Padding::ZERO);
            bar.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, bar_size), theme.grid, 2.0);
            if note.indeterminate {
                let time = state.ctx.input(|input| input.time) as f32;
                let travel = bar_size.x - 56.0;
                let x = (time * 0.12).fract() * travel;
                bar.paint_rect_filled(
                    Rect::from_min_size(Pos2::new(x, 0.0), vec2(56.0, 4.0)),
                    theme.accent,
                    2.0,
                );
            } else if let Some(progress) = note.progress {
                bar.paint_rect_filled(
                    Rect::from_min_size(
                        Pos2::ZERO,
                        vec2(bar_size.x * progress.clamp(0.0, 1.0), 4.0),
                    ),
                    theme.accent,
                    2.0,
                );
            }
            column.add(bar);
            state.ctx.request_repaint();
        }
        panel.add(column);
        ui.overlay(panel, rect);
    }

    if let Some(progress) = state.ui.render_progress {
        let rect = anchored_rect(screen, vec2(260.0, 84.0), OverlayAnchor::RightTop, 12.0);
        let mut panel = panel_child(ui, rect, theme.panel_light, theme.grid_strong);
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            format!(
                "Rendering mixdown · {:.0}%",
                progress.clamp(0.0, 1.0) * 100.0
            ),
            UiTextStyle {
                font: UiFont::proportional(13.0),
                color: theme.text,
            },
        );
        let mut bar = column.stack(Padding::ZERO);
        let bar_size = vec2(240.0, 8.0);
        bar.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, bar_size), theme.grid, 4.0);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(240.0 * progress.clamp(0.0, 1.0), 8.0)),
            theme.accent,
            4.0,
        );
        bar.set_min_size(bar_size);
        column.add(bar);
        if column
            .button_with_id("overlay.cancel-render", "Cancel")
            .pressed()
        {
            state.ui.emit(UiIntent::CancelRender);
        }
        panel.add(column);
        ui.overlay(panel, rect);
    }

    if state.runtime.engine_crashed {
        let rect = anchored_rect(screen, vec2(600.0, 44.0), OverlayAnchor::CenterTop, 54.0);
        let mut panel = panel_child(
            ui,
            rect,
            UiColor::rgb(58, 26, 28),
            UiColor::rgb(240, 120, 110),
        );
        let mut row = panel.row(10.0, Padding::symmetric(14.0, 10.0));
        row.label_with_style(
            "The audio engine crashed. Playback is stopped to protect the app.",
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: UiColor::rgb(255, 200, 195),
            },
        );
        if row
            .button_with_id("overlay.restart-engine", "Restart engine")
            .pressed()
        {
            state.ui.emit(UiIntent::RestartAudioEngine);
        }
        panel.add(row);
        ui.overlay(panel, rect);
    }

    if state.runtime.audio_device_lost {
        let rect = anchored_rect(screen, vec2(640.0, 92.0), OverlayAnchor::CenterTop, 54.0);
        let mut panel = panel_child(
            ui,
            rect,
            UiColor::rgb(58, 48, 24),
            UiColor::rgb(238, 196, 96),
        );
        let mut column = panel.column(4.0, Padding::symmetric(14.0, 10.0));
        column.label_with_style(
            state
                .runtime
                .audio_device_lost_message
                .as_deref()
                .unwrap_or("The audio output device is unavailable."),
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: UiColor::rgb(255, 232, 178),
            },
        );
        column.label_with_style(
            "Playback is paused. Reconnect the device or choose another output in Audio Settings.",
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: UiColor::rgb(238, 196, 96),
            },
        );
        let mut row = column.row(8.0, Padding::ZERO);
        if row
            .button_with_id("overlay.retry-audio", "Retry now")
            .pressed()
        {
            state.ui.emit(UiIntent::RestartAudioEngine);
        }
        if row
            .button_with_id("overlay.audio-settings", "Audio settings")
            .pressed()
        {
            state.ui.open_settings(state.runtime);
        }
        column.add(row);
        panel.add(column);
        ui.overlay(panel, rect);
    }
}
