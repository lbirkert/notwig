//! Help window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::state::ui_state::CoreUiState;
use egui::emath::vec2;
use notwig_ext_core::core_ui_state;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{UiFont, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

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
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreHelp;

impl Help for CoreHelp {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        self.draw_pane(&mut ui);
        Ok(ui)
    }
}

/// Registers the help window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(HelpEp);
    pack.adds(HelpEp, || CoreHelp);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreHelp {
    fn draw_pane(&self, ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
            let screen = state.ctx.screen_rect();
            draw_window(
                ui,
                state,
                "help",
                "Keyboard & workflow",
                egui::Rect::from_min_size(
                    egui::pos2(screen.center().x - 260.0, screen.top() + 60.0),
                    vec2(520.0, 560.0),
                ),
                state.ui.show_help,
                |ui, state| {
                    let mut help_scroll = state.ui.help_scroll;
                    notwig_ui::widgets::scroll_area(
                        ui,
                        "help.scroll",
                        &mut help_scroll,
                        470.0,
                        |ui| {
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
                                    ui.label_with_style(
                                        format!(
                                            "{}  {} — {}",
                                            crate::help_drawer::binding_label(
                                                &state.ui.shortcuts,
                                                spec.command
                                            ),
                                            spec.label,
                                            spec.description
                                        ),
                                        UiTextStyle {
                                            font: UiFont::proportional(12.0),
                                            color: theme.text,
                                        },
                                    );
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
                                ui.label_with_style(
                                    format!("{key}: {action}"),
                                    UiTextStyle {
                                        font: UiFont::proportional(12.0),
                                        color: theme.text_muted,
                                    },
                                );
                            }
                        },
                    );
                    state.ui.help_scroll = help_scroll;
                    if ui.button_with_id("help.close", "Close").pressed() {
                        state.ui.show_help = false;
                    }
                },
            );
        });
    }
}
