//! Notifications window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::shell::intent::UiIntent;
use crate::state::ui_state::CoreUiState;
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
        let mut app_data = cx.extension(crate::AppStateEp).get().await?;
        let host = cx
            .state::<crate::HostUiContext>()
            .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
        let result = host
            .with_frame(|frame| -> Result<_, crate::ExtensionError> {
                let mut state = crate::state::CoreUiState {
                    ui: &mut app_data,
                    doc: &frame.doc,
                    runtime: &frame.runtime,
                    ctx: &frame.ctx,
                };
                self.draw_pane(&mut ui, &mut state);
                Ok(ui)
            })
            .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??;
        cx.extension(crate::AppStateEp).set(app_data).await?;
        Ok(result)
    }
}

/// Registers the notifications window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(NotificationsEp);
    pack.adds(NotificationsEp, || CoreNotifications);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreNotifications {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
        let theme = Theme::default();
        let screen = state.ctx.screen_rect();
        draw_window(
            ui,
            state,
            "notifications",
            "Notifications",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 180.0, screen.top() + 120.0),
                vec2(360.0, 220.0),
            ),
            state.ui.show_notifications,
            |ui, state| {
                if state.ui.state.notifications.is_empty() {
                    ui.label_with_style(
                        "No notifications.",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                }
                for note in &state.ui.state.notifications {
                    ui.label_with_style(
                        note.message.clone(),
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text,
                        },
                    );
                }
                if ui.button_with_id("notifications.clear", "Clear").pressed() {
                    state.ui.emit(UiIntent::ClearNotifications);
                }
                if ui.button_with_id("notifications.close", "Close").pressed() {
                    state.ui.show_notifications = false;
                }
            },
        );
    }
}
