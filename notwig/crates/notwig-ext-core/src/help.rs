//! Help window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::state::AppUiState;
use egui::emath::vec2;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{UiFont, UiTextStyle};
use std::sync::{Arc, Mutex};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

pub(crate) fn binding_label(
    shortcuts: &crate::shell::commands::Shortcuts,
    command: crate::shell::commands::ShortcutCommand,
) -> String {
    let bindings = shortcuts.bindings(command);
    if bindings.is_empty() {
        "Unassigned".to_owned()
    } else {
        bindings
            .iter()
            .map(|chord| chord.label())
            .collect::<Vec<_>>()
            .join(" / ")
    }
}

/// Draws the help window.
#[teilbar_ext_trait]
pub trait Help {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the help window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Help, count = 1)]
pub struct HelpEp;

/// Default host implementation of the help window.
#[derive(Debug, Clone, Default)]
pub struct CoreHelp {
    scroll: Arc<Mutex<egui::Vec2>>,
}

impl Help for CoreHelp {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut ui_state = crate::state::AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            commands: crate::state::take::<crate::state::AppCommandState>(cx),
            ..Default::default()
        };
        self.draw_pane(&mut ui, &mut ui_state);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.commands);
        Ok(ui)
    }
}

/// Registers the help window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(HelpEp);
    pack.adds(HelpEp, CoreHelp::default);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreHelp {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut AppUiState) {
        let theme = Theme::default();
        let screen = ui.clip_rect();
        let closed = draw_window(
            ui,
            state,
            "help",
            "Keyboard & workflow",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 260.0, screen.top() + 60.0),
                vec2(520.0, 560.0),
            ),
            state.shell.show_help,
            |ui, state| {
                let mut help_scroll = *self.scroll.lock().unwrap();
                notwig_ui::widgets::scroll_area(ui, "help.scroll", &mut help_scroll, 470.0, |ui| {
                    ui.label_with_style(
                        "Command shortcuts reflect your current bindings; customize them in \
                         Settings -> Shortcuts.",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                    for category in crate::shell::commands::CommandCategory::ALL {
                        ui.label_with_style(
                            category.label(),
                            UiTextStyle {
                                font: UiFont::proportional(11.0),
                                color: theme.text_muted,
                            },
                        );
                        for spec in crate::shell::commands::COMMANDS
                            .iter()
                            .filter(|spec| spec.category == category)
                        {
                            ui_scope!(ui.row(8.0, Padding::ZERO), {
                                ui.label_with_style(
                                    crate::help::binding_label(
                                        &state.commands.shortcuts,
                                        spec.command,
                                    ),
                                    UiTextStyle {
                                        font: UiFont::monospace(11.0),
                                        color: theme.accent,
                                    },
                                );
                                ui.label_with_style(
                                    format!("{} — {}", spec.label, spec.description),
                                    UiTextStyle {
                                        font: UiFont::proportional(12.0),
                                        color: theme.text,
                                    },
                                );
                            });
                        }
                    }
                    ui.separator();
                    ui.label_with_style(
                        "Mouse & workflow",
                        UiTextStyle {
                            font: UiFont::proportional(11.0),
                            color: theme.text_muted,
                        },
                    );
                    for (key, action) in [
                        ("Alt while dragging", "Bypass 1/16 snapping"),
                        ("Double-click empty lane", "Create 4-beat MIDI clip"),
                        ("Drag clip body / edges", "Move or trim clip"),
                        ("Right-click clip", "Mute, duplicate, delete"),
                        (
                            "Click ruler",
                            "Set play start (does not move the playhead while playing)",
                        ),
                        (
                            "Drag lower half of a lane",
                            "Select a time range across lanes (Shift bypasses snap)",
                        ),
                        ("Shift+drag ruler", "Set loop range"),
                        ("Middle-drag", "Pan timeline horizontally / zoom vertically"),
                        ("Pinch / two-finger swipe", "Zoom / pan the whole timeline"),
                        ("Drag audio file", "Import and place it on an audio track"),
                        (
                            "EQ band number",
                            "Drag gain/frequency; handle adjusts Q/frequency",
                        ),
                    ] {
                        ui_scope!(ui.row(8.0, Padding::ZERO), {
                            ui.label_with_style(
                                key,
                                UiTextStyle {
                                    font: UiFont::monospace(11.0),
                                    color: theme.accent,
                                },
                            );
                            ui.label_with_style(
                                action,
                                UiTextStyle {
                                    font: UiFont::proportional(12.0),
                                    color: theme.text_muted,
                                },
                            );
                        });
                    }
                });
                *self.scroll.lock().unwrap() = help_scroll;
            },
        );
        if closed {
            state.shell.show_help = false;
        }
    }
}
