//! Root application shell extension definition.

use crate::PACK;
use crate::block_on;
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;
use ui_scope;

use crate::shell::ui_state::CoreUiState;

/// Draws the app shell through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait App {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the app shell.
#[teilbar_ext_point(PACK, App, count = 1)]
pub struct AppEp;

/// The single root extension. It draws the whole application directly via
/// extension calls; no host crate performs layout.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreApp;

impl App for CoreApp {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        root: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut state = block_on(cx.extension(notwig_ext_core::AppStateEp).get())?;
        let mut root = root;
        {
            let mut ui = root.column(0.0, Padding::ZERO);
            let available = ui.available_size();
            if let Ok(child) = block_on(cx.extension(notwig_ext_core::AppBarEp).draw(ui.child())) {
                ui.add(child);
            }
            if let Ok(child) = block_on(cx.extension(notwig_ext_core::TopBarEp).draw(ui.child())) {
                ui.add(child);
            }
            // The top bar row overshoots its visual 28px rect by 12px of padding;
            // rewind the cursor so the gap and body land on baseline rows.
            let overshoot =
                (ui.min_rect().bottom() - crate::APP_BAR_HEIGHT - crate::TOP_BAR_HEIGHT).max(0.0);
            let chrome_clip = ui.clip_rect();
            ui.translate_layout(vec2(0.0, -overshoot));
            ui.set_clip_rect(chrome_clip);
            let mut gap = ui.child_sized(vec2(available.x, crate::TOP_GAP_HEIGHT));
            gap.set_min_size(vec2(available.x, crate::TOP_GAP_HEIGHT));
            gap.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, vec2(available.x, crate::TOP_GAP_HEIGHT)),
                UiColor::rgba(0, 0, 0, 255),
                0.0,
            );
            ui.add(gap);
            let body_height =
                (available.y - crate::SHELL_TOP_HEIGHT - crate::STATUS_BAR_HEIGHT).max(0.0);
            if state.show_info {
                ui_scope!(ui.row(0.0, Padding::ZERO), {
                    let sidebar_width = state.sidebar_width.clamp(160.0, 520.0);
                    let sidebar_ui = ui.child_sized(vec2(sidebar_width, body_height));
                    let sidebar_ui =
                        block_on(cx.extension(notwig_ext_core::SidebarEp).draw(sidebar_ui))
                            .unwrap_or_else(|_| {
                                ui.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(crate::SIDEBAR_WIDTH, body_height),
                                ))
                            });
                    ui.add(sidebar_ui);
                    let mut divider = ui.child_sized(vec2(6.0, body_height));
                    let divider_response = notwig_ui::widgets::resize_handle_axis(
                        &mut divider,
                        "sidebar.resize",
                        vec2(6.0, body_height),
                        false,
                    );
                    let divider_theme = Theme::default();
                    divider.paint_rect_filled(
                        Rect::from_min_size(Pos2::new(2.0, 0.0), vec2(1.0, body_height)),
                        divider_theme.grid,
                        0.0,
                    );
                    let divider_rect = divider.min_rect();
                    if divider_response.dragged() {
                        let width = (state.sidebar_width + divider_response.drag_delta().x)
                            .clamp(80.0, 520.0);
                        if width < 120.0 {
                            state.show_info = false;
                            state.sidebar_width = 250.0;
                        } else {
                            state.sidebar_width = width;
                        }
                    }
                    ui.add(divider);
                    if let Some(pointer) = ui.input().pointer_pos
                        && divider_rect.contains(pointer)
                    {
                        let theme = Theme::default();
                        let rect =
                            Rect::from_min_size(pointer + vec2(12.0, 12.0), vec2(150.0, 20.0));
                        let mut tip = ui.child_at(rect);
                        tip.paint_rect(
                            Rect::from_min_size(Pos2::ZERO, rect.size()),
                            Some(theme.panel_light),
                            Some((theme.grid_strong, 1.0)),
                            4.0,
                        );
                        tip.label_with_style(
                            "Drag left to collapse",
                            UiTextStyle {
                                font: UiFont::proportional(11.0),
                                color: theme.text,
                            },
                        );
                        ui.overlay(tip, rect);
                    }
                    let main_width = (available.x - sidebar_width - 6.0).max(1.0);
                    ui_scope!(ui.column(0.0, Padding::ZERO), {
                        let device_open = state.opened_editor == 0;
                        let automation_open = state.opened_editor == 3 && state.automation_editor;
                        let audio_open = state.clip_editor && !device_open;
                        let midi_open = state.midi_editor && !audio_open && !device_open;
                        let extension_panel = state.extension_panel.clone();
                        let stored_extension_height = if state.extension_panel_height > 0.0 {
                            state.extension_panel_height
                        } else {
                            crate::EXTENSION_PANEL_HEIGHT
                        };
                        let extension_height = if extension_panel.is_some() {
                            stored_extension_height.clamp(100.0, (body_height - 240.0).max(100.0))
                        } else {
                            0.0
                        };
                        let extension_handle_height =
                            if extension_panel.is_some() { 6.0 } else { 0.0 };
                        if extension_panel.is_some() {
                            state.extension_panel_height = extension_height;
                        }
                        let editor_open = device_open || automation_open || audio_open || midi_open;
                        let preferred_height = if device_open {
                            crate::DEVICE_EDITOR_HEIGHT
                        } else if automation_open {
                            crate::AUTOMATION_EDITOR_HEIGHT
                        } else if midi_open {
                            crate::MIDI_EDITOR_HEIGHT
                        } else {
                            crate::AUDIO_EDITOR_HEIGHT
                        };
                        let stored_height = if state.editor_panel_height > 0.0 {
                            state.editor_panel_height
                        } else {
                            preferred_height
                        };
                        let editor_height = if editor_open {
                            if body_height < 380.0 {
                                body_height
                            } else {
                                stored_height.clamp(
                                    120.0,
                                    (body_height
                                        - extension_height
                                        - extension_handle_height
                                        - 120.0)
                                        .max(120.0),
                                )
                            }
                        } else {
                            0.0
                        };
                        let handle_height = if editor_height > 0.0 { 6.0 } else { 0.0 };
                        let arranger_height = (body_height
                            - editor_height
                            - handle_height
                            - extension_height
                            - extension_handle_height)
                            .max(0.0);
                        if arranger_height > 40.0 {
                            let arranger_ui = ui.child_sized(vec2(main_width, arranger_height));
                            let arranger_ui = block_on(
                                cx.extension(notwig_ext_core::ArrangerEp).draw(arranger_ui),
                            )
                            .unwrap_or_else(|_| {
                                ui.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(main_width, arranger_height),
                                ))
                            });
                            ui.add(arranger_ui);
                        }
                        if editor_height > 0.0 {
                            let mut handle = ui.child_sized(vec2(main_width, handle_height));
                            let handle_response = notwig_ui::widgets::resize_handle_axis(
                                &mut handle,
                                "editor.panel.resize",
                                vec2(main_width, handle_height),
                                true,
                            );
                            if handle_response.dragged() {
                                state.editor_panel_height = (state.editor_panel_height
                                    - handle_response.drag_delta().y)
                                    .clamp(
                                        120.0,
                                        (body_height - extension_height - 120.0).max(120.0),
                                    );
                            }
                            notwig_ui::widgets::tooltip(
                                &mut handle,
                                &handle_response,
                                "Drag down to close",
                            );
                            ui.add(handle);
                            let editor_ui = if automation_open {
                                let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                block_on(
                                    cx.extension(notwig_ext_core::AutomationEditorEp)
                                        .draw(editor_ui),
                                )
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, editor_height),
                                    ))
                                })
                            } else if device_open {
                                let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                block_on(
                                    cx.extension(notwig_ext_core::DeviceEditorEp)
                                        .draw(editor_ui),
                                )
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, editor_height),
                                    ))
                                })
                            } else if audio_open {
                                let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                block_on(
                                    cx.extension(notwig_ext_core::AudioEditorEp).draw(editor_ui),
                                )
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, editor_height),
                                    ))
                                })
                            } else if midi_open {
                                let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                block_on(
                                    cx.extension(notwig_ext_core::MidiEditorEp).draw(editor_ui),
                                )
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, editor_height),
                                    ))
                                })
                            } else {
                                ui.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(main_width, editor_height),
                                ))
                            };
                            ui.add(editor_ui);
                        }
                        if extension_panel.is_some() {
                            let mut handle =
                                ui.child_sized(vec2(main_width, extension_handle_height));
                            let handle_response = notwig_ui::widgets::resize_handle_axis(
                                &mut handle,
                                "extension.panel.resize",
                                vec2(main_width, extension_handle_height),
                                true,
                            );
                            if handle_response.dragged() {
                                state.extension_panel_height = (extension_height
                                    - handle_response.drag_delta().y)
                                    .clamp(100.0, (body_height - 240.0).max(100.0));
                            }
                            notwig_ui::widgets::tooltip(
                                &mut handle,
                                &handle_response,
                                "Drag down to close",
                            );
                            ui.add(handle);
                        }
                        if extension_panel.is_some() {
                            let panel_ui = ui.child_sized(vec2(main_width, extension_height));
                            let panel_ui = block_on(
                                cx.extension(notwig_ext_core::ExtensionBottomPanelEp)
                                    .draw(panel_ui),
                            )
                            .unwrap_or_else(|_| {
                                ui.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(main_width, extension_height),
                                ))
                            });
                            ui.add(panel_ui);
                        }
                    });
                });
            } else {
                let arranger_ui = ui.child_sized(vec2(available.x, body_height));
                let arranger_ui =
                    block_on(cx.extension(notwig_ext_core::ArrangerEp).draw(arranger_ui))
                        .unwrap_or_else(|_| {
                            ui.child_at(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                vec2(available.x, body_height),
                            ))
                        });
                ui.add(arranger_ui);
            }
            // The body panes overflow their allocated rect by a few pixels in
            // flow; rewind so the status bar begins on the baseline row.
            let body_overflow =
                (ui.min_rect().bottom() - crate::SHELL_TOP_HEIGHT - body_height).max(0.0);
            let body_clip = ui.clip_rect();
            ui.translate_layout(vec2(0.0, -body_overflow));
            ui.set_clip_rect(body_clip);
            if let Ok(child) = block_on(cx.extension(notwig_ext_core::StatusBarEp).draw(ui.child()))
            {
                ui.add(child);
            }
            if let Ok(child) = block_on(
                cx.extension(notwig_ext_core::CommandPaletteEp)
                    .draw(ui.child()),
            ) {
                ui.add(child);
            }
            if let Ok(child) = block_on(cx.extension(notwig_ext_core::WindowsEp).draw(ui.child())) {
                ui.add(child);
            }
            root.add(ui);
        }
        Ok(root)
    }
}

/// Registers the app shell point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.adds(AppEp, || CoreApp);
}
// Builder-based shell region helpers inlined into the root extension.

use egui::emath::{Pos2, Rect, Vec2, vec2};
use notwig_ext_core::ExtensionError;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar_ui::UiBuilder;

use crate::shell::AppUiState;
use crate::shell::intent::UiIntent;
use crate::shell::ui_state::CoreUiState;

pub(crate) const APP_BAR_HEIGHT: f32 = 28.0;
pub(crate) const TOP_BAR_HEIGHT: f32 = 28.0;
pub(crate) const TOP_GAP_HEIGHT: f32 = 10.0;
pub(crate) const STATUS_BAR_HEIGHT: f32 = 40.0;
pub(crate) const AUDIO_EDITOR_HEIGHT: f32 = 420.0;
pub(crate) const MIDI_EDITOR_HEIGHT: f32 = 440.0;
pub(crate) const AUTOMATION_EDITOR_HEIGHT: f32 = 300.0;
pub(crate) const DEVICE_EDITOR_HEIGHT: f32 = 260.0;
pub(crate) const EXTENSION_PANEL_HEIGHT: f32 = 300.0;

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

pub(crate) fn draw_window(
    ui: &mut UiBuilder,
    state: &mut CoreUiState<'_>,
    key: &str,
    title: &str,
    default_rect: egui::Rect,
    open: bool,
    build: impl FnOnce(&mut UiBuilder, &mut CoreUiState<'_>),
) {
    if !open {
        return;
    }
    let mut rect = *state.ui.window_rects.get(key).unwrap_or(&default_rect);
    notwig_ui::widgets::window(ui, format!("window.{key}"), &mut rect, title, |ui| {
        build(ui, state);
    });
    state.ui.window_rects.insert(key.to_owned(), rect);
}

pub(crate) fn draw_window_closable(
    ui: &mut UiBuilder,
    state: &mut CoreUiState<'_>,
    key: &str,
    title: &str,
    default_rect: egui::Rect,
    open: bool,
    build: impl FnOnce(&mut UiBuilder, &mut CoreUiState<'_>),
) -> bool {
    if !open {
        return false;
    }
    let mut rect = *state.ui.window_rects.get(key).unwrap_or(&default_rect);
    let closed = notwig_ui::widgets::window_with_close(
        ui,
        format!("window.{key}"),
        &mut rect,
        title,
        |ui| {
            build(ui, state);
        },
    );
    state.ui.window_rects.insert(key.to_owned(), rect);
    closed
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BrowserCategory {
    Stock,
    Extension,
    Plugin,
}

#[derive(Clone)]
struct BrowserChoice {
    name: String,
    type_id: String,
    version: notwig_core::SchemaVersion,
    kind: notwig_core::DeviceKind,
    category: BrowserCategory,
}

pub(crate) fn browser_row(
    ui: &mut UiBuilder,
    id: String,
    label: &str,
    selected: bool,
    theme: Theme,
) -> teilbar_ui::Response {
    let mut row = ui.stack(Padding::ZERO);
    let size = vec2(250.0, 22.0);
    row.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        if selected {
            theme.accent_dim
        } else {
            theme.panel
        },
        3.0,
    );
    row.label_left_centered(
        label,
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: if selected {
                theme.text
            } else {
                theme.text_muted
            },
        },
        vec2(244.0, size.y),
    );
    row.set_min_size(size);
    let response = ui.add_with_response(row, id);
    if response.hovered() {
        ui.set_cursor_icon(crate::shell::UiCursor::PointingHand);
        ui.paint_rect_at(
            response.rect.min,
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            None,
            Some((theme.grid_strong, 1.0)),
            3.0,
        );
    }
    response
}

pub(crate) fn device_browser_window(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let Some(mut browser) = state.ui.device_browser.take() else {
        return;
    };
    let stock = [
        (
            "Tool",
            notwig_core::dsp::stock::TOOL_TYPE_ID,
            notwig_core::DeviceKind::AudioFx,
        ),
        (
            "EQ",
            notwig_core::dsp::stock::EQ_TYPE_ID,
            notwig_core::DeviceKind::AudioFx,
        ),
        (
            "Chain",
            notwig_core::dsp::stock::CHAIN_TYPE_ID,
            notwig_core::DeviceKind::Container,
        ),
    ]
    .into_iter()
    .map(|(name, type_id, kind)| BrowserChoice {
        name: name.to_owned(),
        type_id: type_id.to_owned(),
        version: notwig_core::SchemaVersion::V0,
        kind,
        category: BrowserCategory::Stock,
    })
    .collect::<Vec<_>>();
    let extensions = state
        .ui
        .registry
        .iter()
        .filter(|spec| {
            spec.type_id != notwig_core::dsp::stock::TOOL_TYPE_ID
                && spec.type_id != notwig_core::dsp::stock::EQ_TYPE_ID
                && spec.type_id != notwig_core::dsp::stock::CHAIN_TYPE_ID
        })
        .map(|spec| BrowserChoice {
            name: spec.name.clone(),
            type_id: spec.type_id.clone(),
            version: spec.version,
            kind: spec.kind,
            category: BrowserCategory::Extension,
        })
        .collect::<Vec<_>>();
    let plugins = state
        .runtime
        .plugins
        .iter()
        .map(|plugin| BrowserChoice {
            name: plugin.name.clone(),
            type_id: plugin.type_id.clone(),
            version: notwig_core::SchemaVersion::V0,
            kind: plugin.kind,
            category: BrowserCategory::Plugin,
        })
        .collect::<Vec<_>>();
    let theme = Theme::default();
    let screen = state.ctx.screen_rect();
    let mut rect =
        *state
            .ui
            .window_rects
            .get("device-browser")
            .unwrap_or(&egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 190.0, screen.top() + 100.0),
                vec2(380.0, 440.0),
            ));
    let mut chosen: Option<BrowserChoice> = None;
    let mut close = false;
    notwig_ui::widgets::window(ui, "window.device-browser", &mut rect, "Add Device", |ui| {
        let response = notwig_ui::widgets::text_edit_hint(
            ui,
            "device.browser.search",
            &mut browser.search,
            "Search devices",
        );
        if browser.focus_search {
            ui.request_focus("device.browser.search");
            browser.focus_search = false;
        }
        if response.pressed() {
            browser.selected = 0;
            browser.scroll = 0.0;
        }
        ui.separator();
        let needle = browser.search.to_lowercase();
        let matches = |choice: &BrowserChoice| {
            needle.is_empty()
                || choice.name.to_lowercase().contains(&needle)
                || choice.type_id.to_lowercase().contains(&needle)
        };
        let sections = [
            (
                "STOCK",
                stock
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
            (
                "EXTENSIONS",
                extensions
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
            (
                "PLUGINS",
                plugins
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
        ];
        let all = sections
            .iter()
            .flat_map(|(_, entries)| entries.iter().copied())
            .collect::<Vec<_>>();
        if all.is_empty() {
            browser.selected = 0;
        } else {
            browser.selected = browser.selected.min(all.len() - 1);
        }
        if let Some(choice) = state.ctx.input(|input| {
            if input.key_pressed(egui::Key::ArrowDown) && !all.is_empty() {
                browser.selected = (browser.selected + 1).min(all.len() - 1);
                browser.scroll = (browser.selected as f32 * 22.0 - 88.0).max(0.0);
            }
            if input.key_pressed(egui::Key::ArrowUp) && !all.is_empty() {
                browser.selected = browser.selected.saturating_sub(1);
                browser.scroll = (browser.selected as f32 * 22.0 - 88.0).max(0.0);
            }
            if input.key_pressed(egui::Key::Enter) {
                all.get(browser.selected).map(|choice| (*choice).clone())
            } else {
                None
            }
        }) {
            chosen = Some(choice);
        }
        if state
            .ctx
            .input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        let mut scroll = vec2(0.0, browser.scroll);
        notwig_ui::widgets::scroll_area(ui, "device.browser.scroll", &mut scroll, 280.0, |area| {
            let mut rows = area.column(2.0, Padding::ZERO);
            let mut index = 0usize;
            for (label, entries) in &sections {
                if entries.is_empty() {
                    continue;
                }
                rows.label_with_style(
                    *label,
                    UiTextStyle {
                        font: UiFont::proportional(10.0),
                        color: theme.text_muted,
                    },
                );
                for choice in entries {
                    let selected = index == browser.selected;
                    index += 1;
                    let tag = match choice.category {
                        BrowserCategory::Stock => "",
                        BrowserCategory::Extension => "EXT",
                        BrowserCategory::Plugin => "PLUGIN",
                    };
                    let prefix = if selected { "> " } else { "  " };
                    let label = if tag.is_empty() {
                        format!("{prefix}{}", choice.name)
                    } else {
                        format!("{prefix}{}  ·  {tag}", choice.name)
                    };
                    if browser_row(
                        &mut rows,
                        format!("device.browser.{}", choice.type_id),
                        &label,
                        selected,
                        theme,
                    )
                    .pressed()
                    {
                        chosen = Some((*choice).clone());
                    }
                }
            }
            rows.label_with_style(
                if all.is_empty() {
                    "No devices match the search."
                } else {
                    ""
                },
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: theme.text_muted,
                },
            );
            area.add(rows);
        });
        browser.scroll = scroll.y;
        if ui
            .button_with_id("device.browser.cancel", "Close")
            .pressed()
        {
            close = true;
        }
    });
    state.ui.window_rects.insert("device-browser".into(), rect);
    if let Some(choice) = chosen {
        match choice.category {
            BrowserCategory::Stock => state.ui.emit(UiIntent::InsertStockDevice {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                kind: choice.kind,
                index: Some(browser.index),
            }),
            BrowserCategory::Extension => state.ui.emit(UiIntent::InsertDevice {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                version: choice.version,
                kind: choice.kind,
                index: Some(browser.index),
            }),
            BrowserCategory::Plugin => state.ui.emit(UiIntent::InsertPlugin {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                kind: choice.kind,
                index: Some(browser.index),
            }),
        }
        state.ui.device_browser = None;
    } else if close {
        state.ui.device_browser = None;
    } else {
        state.ui.device_browser = Some(browser);
    }
}

pub(crate) fn settings_nav_item(
    ui: &mut UiBuilder,
    id: String,
    label: &str,
    selected: bool,
    theme: Theme,
) -> teilbar_ui::Response {
    let mut item = ui.stack(Padding::ZERO);
    let size = vec2(220.0, 24.0);
    item.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        if selected {
            theme.accent_dim
        } else {
            theme.panel
        },
        4.0,
    );
    item.label_left_centered(
        label,
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: if selected {
                theme.text
            } else {
                theme.text_muted
            },
        },
        vec2(208.0, size.y),
    );
    item.set_min_size(size);
    let response = ui.add_with_response(item, id);
    if response.hovered() {
        ui.set_cursor_icon(crate::shell::UiCursor::PointingHand);
        ui.paint_rect_at(
            response.rect.min,
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            None,
            Some((theme.grid_strong, 1.0)),
            4.0,
        );
    }
    response
}

pub(crate) fn settings_category_label(category: crate::settings::SettingsCategory) -> &'static str {
    match category {
        crate::settings::SettingsCategory::Shortcuts => "Shortcuts",
        crate::settings::SettingsCategory::Extensions => "Extensions",
        crate::settings::SettingsCategory::Audio => "Audio",
    }
}

pub(crate) fn recovery_window(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let Some(recovery) = state.runtime.recovery.clone() else {
        return;
    };
    let theme = Theme::default();
    let screen = state.ctx.screen_rect();
    let dim_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, screen.size());
    let mut dim = ui.child_at(screen);
    dim.paint_rect_filled(dim_rect, UiColor::rgba(0, 0, 0, 120), 0.0);
    ui.overlay(dim, screen);
    draw_window(
        ui,
        state,
        "recovery",
        "Recover unsaved changes?",
        egui::Rect::from_min_size(
            egui::pos2(screen.center().x - 260.0, screen.top() + 100.0),
            vec2(520.0, 360.0),
        ),
        true,
        |ui, state| {
            ui.label_with_style(
                "A previous session did not close cleanly. Autosave snapshots are available.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text,
                },
            );
            if recovery.candidates.is_empty() {
                ui.label_with_style(
                    format!("Project: {}", recovery.project_name),
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color: theme.text_muted,
                    },
                );
                if let Some(bundle) = &recovery.bundle {
                    ui.label_with_style(
                        format!("Bundle: {}", bundle.display()),
                        UiTextStyle {
                            font: UiFont::proportional(11.0),
                            color: theme.text_muted,
                        },
                    );
                }
            } else {
                ui.label_with_style(
                    "Select a project to recover or discard its autosaves.",
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color: theme.text_muted,
                    },
                );
                let mut list = ui.column(2.0, Padding::ZERO);
                for candidate in &recovery.candidates {
                    let selected = recovery.selected.as_ref() == Some(&candidate.bundle);
                    let label = format!(
                        "{} {} ({} autosave(s))",
                        if selected { ">" } else { " " },
                        candidate.project_name,
                        candidate.autosave_count
                    );
                    if list
                        .button_with_id(
                            format!("recovery.candidate.{}", candidate.bundle.display()),
                            label,
                        )
                        .pressed()
                    {
                        state
                            .ui
                            .emit(UiIntent::SelectRecoveryCandidate(candidate.bundle.clone()));
                    }
                    list.label_with_style(
                        candidate.bundle.display().to_string(),
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text_muted,
                        },
                    );
                }
                ui.add(list);
            }
            if let Some(error) = &recovery.error {
                ui.label_with_style(
                    error.clone(),
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: UiColor::rgb(240, 120, 110),
                    },
                );
            }
            ui.separator();
            let mut actions = ui.row(8.0, Padding::ZERO);
            if actions
                .button_with_id("recovery.recover", "Recover latest autosave")
                .pressed()
            {
                state.ui.emit(UiIntent::RecoverAutosave);
            }
            if actions
                .button_with_id("recovery.discard", "Discard")
                .pressed()
            {
                state.ui.emit(UiIntent::DiscardRecovery);
            }
            ui.add(actions);
        },
    );
}
