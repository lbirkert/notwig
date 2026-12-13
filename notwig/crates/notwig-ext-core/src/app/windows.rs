use std::collections::BTreeMap;

use crate::shell::intent::UiIntent;
use crate::state::{AppShellState, ProjectRuntimeView};
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;

pub trait WindowRects {
    fn window_rects_mut(&mut self) -> &mut BTreeMap<String, Rect>;
}

impl WindowRects for AppShellState {
    fn window_rects_mut(&mut self) -> &mut BTreeMap<String, Rect> {
        &mut self.window_rects
    }
}

impl WindowRects for crate::state::AppUiState {
    fn window_rects_mut(&mut self) -> &mut BTreeMap<String, Rect> {
        &mut self.shell.window_rects
    }
}

pub fn draw_window<S: WindowRects>(
    ui: &mut UiBuilder,
    state: &mut S,
    key: &str,
    title: &str,
    default_rect: egui::Rect,
    open: bool,
    build: impl FnOnce(&mut UiBuilder, &mut S),
) -> bool {
    if !open {
        return false;
    }
    let mut rect = *state.window_rects_mut().get(key).unwrap_or(&default_rect);
    let closed = notwig_ui::widgets::window(ui, format!("window.{key}"), &mut rect, title, |ui| {
        build(ui, state);
    });
    state.window_rects_mut().insert(key.to_owned(), rect);
    closed
}

pub fn draw_window_closable<S: WindowRects>(
    ui: &mut UiBuilder,
    state: &mut S,
    key: &str,
    title: &str,
    default_rect: egui::Rect,
    open: bool,
    build: impl FnOnce(&mut UiBuilder, &mut S),
) -> bool {
    if !open {
        return false;
    }
    let mut rect = *state.window_rects_mut().get(key).unwrap_or(&default_rect);
    let closed = notwig_ui::widgets::window_with_close(
        ui,
        format!("window.{key}"),
        &mut rect,
        title,
        |ui| {
            build(ui, state);
        },
    );
    state.window_rects_mut().insert(key.to_owned(), rect);
    closed
}

pub fn settings_nav_item(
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

pub fn settings_category_label(category: crate::settings::SettingsCategory) -> &'static str {
    match category {
        crate::settings::SettingsCategory::Shortcuts => "Shortcuts",
        crate::settings::SettingsCategory::Extensions => "Extensions",
        crate::settings::SettingsCategory::Audio => "Audio",
    }
}

pub fn recovery_window(
    ui: &mut UiBuilder,
    state: &mut AppShellState,
    project: &ProjectRuntimeView,
) {
    let Some(recovery) = project.recovery.clone() else {
        return;
    };
    let theme = Theme::default();
    let screen = ui.clip_rect();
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
                ui_scope!(ui.column(2.0, Padding::ZERO), {
                    for candidate in &recovery.candidates {
                        let selected = recovery.selected.as_ref() == Some(&candidate.bundle);
                        let label = format!(
                            "{} {} ({} autosave(s))",
                            if selected { ">" } else { " " },
                            candidate.project_name,
                            candidate.autosave_count
                        );
                        if ui
                            .button_with_id(
                                format!("recovery.candidate.{}", candidate.bundle.display()),
                                label,
                            )
                            .pressed()
                        {
                            state.emit(UiIntent::SelectRecoveryCandidate(candidate.bundle.clone()));
                        }
                        ui.label_with_style(
                            candidate.bundle.display().to_string(),
                            UiTextStyle {
                                font: UiFont::proportional(10.0),
                                color: theme.text_muted,
                            },
                        );
                    }
                });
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
            ui_scope!(ui.row(8.0, Padding::ZERO), {
                if ui
                    .button_with_id("recovery.recover", "Recover latest autosave")
                    .pressed()
                {
                    state.emit(UiIntent::RecoverAutosave);
                }
                if ui.button_with_id("recovery.discard", "Discard").pressed() {
                    state.emit(UiIntent::DiscardRecovery);
                }
            });
        },
    );
}
