//! Settings window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window_closable;
use crate::state::ui_state::CoreUiState;
use crate::{settings_category_label, settings_nav_item};
use egui::emath::vec2;
use notwig_ext_core::core_ui_state;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the settings window.
#[teilbar_ext_trait]
pub trait Settings {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the settings window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Settings, count = 1)]
pub struct SettingsEp;

/// Default host implementation of the settings window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreSettings;

impl Settings for CoreSettings {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        self.draw_pane(&mut ui);
        Ok(ui)
    }
}

/// Registers the settings window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SettingsEp);
    pack.adds(SettingsEp, || CoreSettings);
}

pub(crate) mod audio;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsCategory {
    Shortcuts,
    Extensions,
    #[default]
    Audio,
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreSettings {
    fn draw_pane(&self, ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
            let screen = state.ctx.screen_rect();
            draw_window_closable(
                ui,
                state,
                "settings",
                "Settings",
                egui::Rect::from_min_size(
                    egui::pos2(screen.center().x - 450.0, screen.top() + 40.0),
                    vec2(900.0, 620.0),
                ),
                state.ui.settings_open,
                |ui, state| {
                    if state
                        .ctx
                        .input(|input| input.key_pressed(egui::Key::Escape))
                    {
                        state.ui.settings_open = false;
                        return;
                    }
                    let mut row = ui.row(14.0, Padding::ZERO);
                    let mut nav = row.column(2.0, Padding::same(8.0));
                    for category in [
                        crate::settings::SettingsCategory::Shortcuts,
                        crate::settings::SettingsCategory::Extensions,
                        crate::settings::SettingsCategory::Audio,
                    ] {
                        let selected = state.ui.settings_category == category;
                        let label = settings_category_label(category);
                        if settings_nav_item(
                            &mut nav,
                            format!("settings.category.{label}"),
                            label,
                            selected,
                            theme,
                        )
                        .pressed()
                        {
                            state.ui.settings_category = category;
                        }
                    }
                    nav.set_min_size(vec2(236.0, 0.0));
                    row.add(nav);
                    let mut settings_scroll = state.ui.settings_scroll;
                    notwig_ui::widgets::scroll_area(
                        &mut row,
                        "settings.content",
                        &mut settings_scroll,
                        540.0,
                        |area| {
                            let mut content = area.column(4.0, Padding::same(14.0));

                            match state.ui.settings_category {
                                crate::settings::SettingsCategory::Audio => {
                                    state
                                        .ui
                                        .audio_settings_page_builder(&mut content, state.runtime);
                                }
                                crate::settings::SettingsCategory::Shortcuts => {
                                    state.ui.capture_shortcut(state.ctx);
                                    content.label_with_style(
                                        "Shortcuts",
                                        UiTextStyle {
                                            font: UiFont::proportional(16.0),
                                            color: theme.text,
                                        },
                                    );
                                    let mut filter = state.ui.shortcut_editor.filter.clone();
                                    notwig_ui::widgets::text_edit_hint(
                                        &mut content,
                                        "settings.shortcuts.search",
                                        &mut filter,
                                        "Search commands",
                                    );
                                    state.ui.shortcut_editor.filter = filter;
                                    let filter = state.ui.shortcut_editor.filter.to_lowercase();
                                    let mut reset = false;
                                    let mut begin_capture = None;
                                    let mut cancel_capture = false;
                                    let mut remove = None;
                                    let mut scroll = state.ui.settings_scroll;
                                    notwig_ui::widgets::scroll_area(
                                        &mut content,
                                        "settings.shortcuts.list",
                                        &mut scroll,
                                        470.0,
                                        |list| {
                                            for spec in crate::shell::commands::COMMANDS {
                                                if !filter.is_empty()
                                                    && !spec.label.to_lowercase().contains(&filter)
                                                {
                                                    continue;
                                                }
                                                let mut row = list.row_centered(6.0, Padding::ZERO);
                                                row.label_with_style(
                                                    spec.label,
                                                    UiTextStyle {
                                                        font: UiFont::proportional(12.0),
                                                        color: theme.text,
                                                    },
                                                );
                                                let capturing =
                                                    state.ui.shortcut_editor.capture.as_deref()
                                                        == Some(spec.command.id());
                                                if capturing {
                                                    row.label_with_style(
                                                        "Press keys…",
                                                        UiTextStyle {
                                                            font: UiFont::proportional(12.0),
                                                            color: theme.accent,
                                                        },
                                                    );
                                                    if row
                                                        .button_with_id(
                                                            format!(
                                                                "settings.shortcuts.cancel.{}",
                                                                spec.command.id()
                                                            ),
                                                            "Cancel",
                                                        )
                                                        .pressed()
                                                    {
                                                        cancel_capture = true;
                                                    }
                                                } else {
                                                    let chords = state
                                                        .ui
                                                        .shortcuts
                                                        .bindings(spec.command)
                                                        .to_vec();
                                                    if chords.is_empty() {
                                                        row.label_with_style(
                                                            "—",
                                                            UiTextStyle {
                                                                font: UiFont::proportional(12.0),
                                                                color: theme.text_muted,
                                                            },
                                                        );
                                                    }
                                                    for chord in chords {
                                                        if row
                                                            .button_with_id(
                                                                format!(
                                                                    "settings.shortcuts.{}.{}",
                                                                    spec.command.id(),
                                                                    chord.label()
                                                                ),
                                                                chord.label(),
                                                            )
                                                            .pressed()
                                                        {
                                                            remove = Some((spec.command, chord));
                                                        }
                                                    }
                                                    if row
                                                        .button_with_id(
                                                            format!(
                                                                "settings.shortcuts.add.{}",
                                                                spec.command.id()
                                                            ),
                                                            "+",
                                                        )
                                                        .pressed()
                                                    {
                                                        begin_capture = Some(spec.command);
                                                    }
                                                }
                                                list.add(row);
                                            }
                                        },
                                    );
                                    state.ui.settings_scroll = scroll;
                                    content.separator();
                                    ui_scope!(content.row(8.0, Padding::ZERO), {
                                        if content
                                            .button_with_id(
                                                "settings.shortcuts.reset",
                                                "Reset defaults",
                                            )
                                            .pressed()
                                        {
                                            reset = true;
                                        }
                                    });
                                    if reset {
                                        state.ui.set_shortcuts(crate::shell::Shortcuts::default());
                                    }
                                    if let Some(command) = begin_capture {
                                        state.ui.shortcut_editor.capture =
                                            Some(command.id().to_owned());
                                    }
                                    if cancel_capture {
                                        state.ui.shortcut_editor.capture = None;
                                    }
                                    if let Some((command, chord)) = remove {
                                        state.ui.shortcuts.remove(command, chord);
                                    }
                                }
                                crate::settings::SettingsCategory::Extensions => {
                                    content.label_with_style(
                                        "Extensions",
                                        UiTextStyle {
                                            font: UiFont::proportional(16.0),
                                            color: theme.text,
                                        },
                                    );
                                    if state.runtime.extensions.is_empty() {
                                        content.label_with_style(
                                            "No extensions installed.",
                                            UiTextStyle {
                                                font: UiFont::proportional(12.0),
                                                color: theme.text_muted,
                                            },
                                        );
                                    }
                                    ui_scope!(content.row(6.0, Padding::ZERO), {
                                        if content
                                            .button_with_id(
                                                "settings.extensions.import",
                                                "Import .ZIP",
                                            )
                                            .pressed()
                                        {
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::ImportExtensionZip,
                                            );
                                        }
                                        if content
                                            .button_with_id("settings.extensions.reload", "Reload")
                                            .pressed()
                                        {
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::ReloadExtensions,
                                            );
                                        }
                                        if content
                                            .button_with_id(
                                                "settings.extensions.refresh",
                                                "Refresh index",
                                            )
                                            .pressed()
                                        {
                                            state.ui.emit(
                                            crate::shell::intent::UiIntent::RefreshExtensionIndex,
                                        );
                                        }
                                    });
                                    content.separator();
                                    content.label_with_style(
                                        "Extension indexes",
                                        UiTextStyle {
                                            font: UiFont::proportional(12.0),
                                            color: theme.text_muted,
                                        },
                                    );
                                    let indexes = state.runtime.extension_indexes.clone();
                                    let mut remove_index = None;
                                    for (index, url) in indexes.iter().enumerate() {
                                        ui_scope!(content.row(6.0, Padding::ZERO), {
                                            content.label_with_style(
                                                url.clone(),
                                                UiTextStyle {
                                                    font: UiFont::proportional(11.0),
                                                    color: theme.text,
                                                },
                                            );
                                            if content
                                                .button_with_id(
                                                    format!(
                                                        "settings.extensions.index.remove.{index}"
                                                    ),
                                                    "Remove",
                                                )
                                                .pressed()
                                            {
                                                remove_index = Some(index);
                                            }
                                        });
                                    }
                                    let mut input = state.ui.extension_index_input.clone();
                                    notwig_ui::widgets::text_edit_hint(
                                        &mut content,
                                        "settings.extensions.index.input",
                                        &mut input,
                                        "Index URL",
                                    );
                                    state.ui.extension_index_input = input;
                                    let mut add_index = false;
                                    let mut refresh_index = false;
                                    ui_scope!(content.row(6.0, Padding::ZERO), {
                                        if content
                                            .button_with_id(
                                                "settings.extensions.index.add",
                                                "Add index",
                                            )
                                            .pressed()
                                        {
                                            add_index = true;
                                        }
                                        if content
                                            .button_with_id(
                                                "settings.extensions.index.refresh",
                                                "Refresh",
                                            )
                                            .pressed()
                                        {
                                            refresh_index = true;
                                        }
                                    });
                                    for error in &state.runtime.extension_index_errors {
                                        content.label_with_style(
                                            error.clone(),
                                            UiTextStyle {
                                                font: UiFont::proportional(11.0),
                                                color: UiColor::rgb(240, 120, 110),
                                            },
                                        );
                                    }
                                    let mut next_indexes = indexes;
                                    if let Some(index) = remove_index {
                                        next_indexes.remove(index);
                                        state.ui.emit(
                                            crate::shell::intent::UiIntent::SetExtensionIndexes {
                                                indexes: next_indexes,
                                            },
                                        );
                                    } else if add_index {
                                        let url = state.ui.extension_index_input.trim().to_owned();
                                        if !url.is_empty() && !next_indexes.contains(&url) {
                                            next_indexes.push(url);
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::SetExtensionIndexes {
                                                    indexes: next_indexes,
                                                },
                                            );
                                            state.ui.extension_index_input.clear();
                                        }
                                    }
                                    if refresh_index {
                                        state.ui.emit(
                                            crate::shell::intent::UiIntent::RefreshExtensionIndex,
                                        );
                                    }
                                    content.separator();
                                    if state.runtime.extension_index_loading {
                                        content.label_with_style(
                                            "Loading extension index…",
                                            UiTextStyle {
                                                font: UiFont::proportional(11.0),
                                                color: theme.text_muted,
                                            },
                                        );
                                    }
                                    if let Some(error) = &state.runtime.extensions_error {
                                        content.label_with_style(
                                            error.clone(),
                                            UiTextStyle {
                                                font: UiFont::proportional(11.0),
                                                color: UiColor::rgb(240, 120, 110),
                                            },
                                        );
                                    }
                                    if state.runtime.extensions.is_empty() {
                                        content.label_with_style(
                                            "No extensions installed.",
                                            UiTextStyle {
                                                font: UiFont::proportional(11.0),
                                                color: theme.text_muted,
                                            },
                                        );
                                    }
                                    let available_count = state
                                        .runtime
                                        .extensions
                                        .iter()
                                        .filter(|extension| {
                                            matches!(
                                                extension.status,
                                                crate::shell::runtime::ExtensionStatusView::Discovered
                                            )
                                        })
                                        .count();
                                    let installed_count = state
                                        .runtime
                                        .extensions
                                        .iter()
                                        .filter(|extension| extension.installed_hash.is_some())
                                        .count();
                                    let mut filters = content.row(6.0, Padding::ZERO);
                                    for (index, label, count) in [
                                        (0u8, "All", state.runtime.extensions.len()),
                                        (1, "Available", available_count),
                                        (2, "Installed", installed_count),
                                    ] {
                                        let text = if state.ui.extension_filter == index {
                                            format!("{label} ({count}) ·")
                                        } else {
                                            format!("{label} ({count})")
                                        };
                                        if filters
                                            .button_with_id(
                                                format!("settings.extensions.filter.{index}"),
                                                text,
                                            )
                                            .pressed()
                                        {
                                            state.ui.extension_filter = index;
                                        }
                                    }
                                    content.add(filters);
                                    let filter = state.ui.extension_filter;
                                    for extension in
                                        state.runtime.extensions.iter().filter(|extension| {
                                            match filter {
                                                1 => matches!(
                                                    extension.status,
                                                    crate::shell::runtime::ExtensionStatusView::Discovered
                                                ),
                                                2 => extension.installed_hash.is_some(),
                                                _ => true,
                                            }
                                        })
                                    {
                                        content.label_with_style(
                                            format!(
                                                "{} · {} · v{} · {} device(s) · {:?}",
                                                extension.name,
                                                extension.vendor,
                                                extension.version,
                                                extension.device_count,
                                                extension.status
                                            ),
                                            UiTextStyle {
                                                font: UiFont::proportional(12.0),
                                                color: theme.text,
                                            },
                                        );
                                        if !extension.targets.is_empty() {
                                            content.label_with_style(
                                                format!(
                                                    "Targets: {}",
                                                    extension.targets.join(", ")
                                                ),
                                                UiTextStyle {
                                                    font: UiFont::proportional(10.0),
                                                    color: theme.text_muted,
                                                },
                                            );
                                        }
                                        if let Some(description) = &extension.description {
                                            content.label_with_style(
                                                description.clone(),
                                                UiTextStyle {
                                                    font: UiFont::proportional(11.0),
                                                    color: theme.text_muted,
                                                },
                                            );
                                        }
                                        if let Some(error) = &extension.error {
                                            content.label_with_style(
                                                error.clone(),
                                                UiTextStyle {
                                                    font: UiFont::proportional(11.0),
                                                    color: UiColor::rgb(240, 120, 110),
                                                },
                                            );
                                        }
                                        ui_scope!(content.row(6.0, Padding::ZERO), {
                                        if content
                                            .button_with_id(
                                                format!(
                                                    "settings.extensions.toggle.{}",
                                                    extension.id
                                                ),
                                                if extension.enabled {
                                                    "Disable"
                                                } else {
                                                    "Enable"
                                                },
                                            )
                                            .pressed()
                                        {
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::SetExtensionEnabled {
                                                    id: extension.id.clone(),
                                                    enabled: !extension.enabled,
                                                },
                                            );
                                        }
                                        if content
                                            .button_with_id(
                                                format!(
                                                    "settings.extensions.reload.{}",
                                                    extension.id
                                                ),
                                                "Reload",
                                            )
                                            .pressed()
                                        {
                                            state
                                                .ui
                                                .emit(crate::shell::intent::UiIntent::ReloadExtensions);
                                        }
                                        if extension.installed_hash.is_some()
                                            && content
                                                .button_with_id(
                                                    format!(
                                                        "settings.extensions.uninstall.{}",
                                                        extension.id
                                                    ),
                                                    "Uninstall",
                                                )
                                                .pressed()
                                        {
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::UninstallExtension {
                                                    id: extension.id.clone(),
                                                },
                                            );
                                        }                                        });
                                        content.separator();
                                    }
                                }
                            }
                            area.add(content);
                        },
                    );
                    state.ui.settings_scroll = settings_scroll;
                    ui.add(row);
                    if ui.button_with_id("settings.close", "Close").pressed() {
                        state.ui.settings_open = false;
                    }
                },
            );
        });
    }
}
