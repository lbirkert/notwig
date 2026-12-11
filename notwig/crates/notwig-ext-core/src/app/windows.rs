use crate::app::*;
use crate::shell::{AppUiState, intent::UiIntent, ui_state::CoreUiState};
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;

pub fn draw_window(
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

pub fn draw_window_closable(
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

pub fn device_browser_window(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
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

pub fn recovery_window(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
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
