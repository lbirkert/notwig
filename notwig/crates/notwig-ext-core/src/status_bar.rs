//! Status bar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::state::{AppEditorState, AppShellState, AppTimelineState, OpenedEditor};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ProjectDoc;
use notwig_ui::Theme;
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the status bar.
#[teilbar_ext_trait]
pub trait StatusBar {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the status bar. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, StatusBar, count = 1)]
pub struct StatusBarEp;

/// Core implementation: draws the status bar directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreStatusBar;

impl StatusBar for CoreStatusBar {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::read::<notwig_core::ProjectDoc>(cx);
        let mut state = StatusBarUi {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
        };
        self.draw_pane(&mut ui, &mut state, &doc);
        crate::state::store(cx, state.shell);
        crate::state::store(cx, state.timeline);
        crate::state::store(cx, state.editors);
        Ok(ui)
    }
}

/// Registers the status bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(StatusBarEp);
    pack.adds(StatusBarEp, || CoreStatusBar);
}

use crate::draw_helpers::{action_button, icon_button_sized, vertical_separator};

struct StatusBarUi {
    shell: AppShellState,
    timeline: AppTimelineState,
    editors: AppEditorState,
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreStatusBar {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut StatusBarUi, doc: &ProjectDoc) {
        let width = ui.available_size().x;

        let theme = Theme::default();
        let size = vec2(width, 40.0);
        ui_scope!(ui.stack(Padding::ZERO), {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                theme.panel_light,
                0.0,
            );
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, vec2(width, 1.0)),
                UiColor::rgb(60, 60, 60),
                0.0,
            );
            ui_scope!(ui.row(6.0, Padding::symmetric(8.0, 8.0)), {
                let info = icon_button_sized(
                    ui,
                    "status.info",
                    Icon::Info,
                    state.shell.show_info,
                    vec2(24.0, 24.0),
                    false,
                );
                if info.hovered() {
                    notwig_ui::widgets::tooltip(ui, &info, "Selection info");
                }
                if info.pressed() {
                    state.shell.show_info = !state.shell.show_info;
                }
                vertical_separator(ui, 24.0);
                let device_open = state.shell.currently_opened == Some(OpenedEditor::DeviceEditor);
                let device = icon_button_sized(
                    ui,
                    "status.device",
                    Icon::Sliders,
                    device_open,
                    vec2(24.0, 24.0),
                    false,
                );
                if device.hovered() {
                    notwig_ui::widgets::tooltip(ui, &device, "Toggle device editor");
                }
                if device.pressed() {
                    state.editors.toggle_device_editor(&mut state.shell);
                }
                let clip_open = matches!(
                    state.shell.currently_opened,
                    Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
                );
                let clip = icon_button_sized(
                    ui,
                    "status.clip",
                    Icon::Clip,
                    clip_open,
                    vec2(24.0, 24.0),
                    false,
                );
                if clip.hovered() {
                    notwig_ui::widgets::tooltip(ui, &clip, "Toggle clip / MIDI editor");
                }
                if clip.pressed() {
                    state
                        .timeline
                        .toggle_clip_editor(&mut state.shell, &mut state.editors, doc);
                }
                ui.spacer(vec2(12.0, 0.0));
                let (action, id, tooltip) = if device_open {
                    (
                        "Hide Device Editor",
                        "status.hide_device",
                        "Close the device editor",
                    )
                } else {
                    (
                        "Show Device Editor",
                        "status.show_device",
                        "Open the device editor",
                    )
                };
                let action_response = action_button(ui, id, action);
                if action_response.hovered() {
                    notwig_ui::widgets::tooltip(ui, &action_response, tooltip);
                }
                if action_response.pressed() {
                    state.editors.toggle_device_editor(&mut state.shell);
                }
            });
            ui.set_min_size(size);
        });
    }
}
