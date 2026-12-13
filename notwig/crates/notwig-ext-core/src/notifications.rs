//! Notifications window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::shell::intent::UiIntent;
use crate::state::AppUiState;
use egui::emath::vec2;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{UiFont, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the notifications window.
#[teilbar_ext_trait]
pub trait Notifications {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the notifications window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Notifications, count = 1)]
pub struct NotificationsEp;

/// Default host implementation of the notifications window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreNotifications;

impl Notifications for CoreNotifications {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut ui_state = crate::state::AppUiState {
            shell: cx.extension(crate::AppShellEp).get().await?,
            ..Default::default()
        };
        self.draw_pane(&mut ui, &mut ui_state);
        cx.extension(crate::AppShellEp).set(ui_state.shell).await?;
        Ok(ui)
    }
}

/// Registers the notifications window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(NotificationsEp);
    pack.adds(NotificationsEp, || CoreNotifications);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreNotifications {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut AppUiState) {
        let theme = Theme::default();
        let screen = ui.clip_rect();
        let closed = draw_window(
            ui,
            state,
            "notifications",
            "Notifications",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 180.0, screen.top() + 120.0),
                vec2(360.0, 220.0),
            ),
            state.shell.show_notifications,
            |ui, state| {
                if state.shell.notifications.is_empty() {
                    ui.label_with_style(
                        "No notifications.",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                }
                for note in &state.shell.notifications {
                    ui.label_with_style(
                        note.message.clone(),
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text,
                        },
                    );
                }
                if ui.button_with_id("notifications.clear", "Clear").pressed() {
                    state.emit(UiIntent::ClearNotifications);
                }
            },
        );
        if closed {
            state.shell.show_notifications = false;
        }
    }
}
