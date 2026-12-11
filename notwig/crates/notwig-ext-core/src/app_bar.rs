//! Application bar extension definition.

use crate::PACK;
use crate::app::APP_BAR_HEIGHT;
use crate::shell::intent::UiIntent;
use crate::state::ui_state::CoreUiState;
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the application bar.
#[teilbar_ext_trait]
pub trait AppBar {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the application bar. Exactly one implementation is active.
#[teilbar_ext_point(PACK, AppBar, count = 1)]
pub struct AppBarEp;

/// Core implementation: draws the app bar directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppBar;

impl AppBar for CoreAppBar {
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

/// Registers the app bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppBarEp);
    pack.adds(AppBarEp, || CoreAppBar);
}

use crate::draw_helpers::{color32, project_display_name};

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreAppBar {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
        let width = ui.available_size().x;

        let size = vec2(width, APP_BAR_HEIGHT);
        ui_scope!(ui.stack(Padding::ZERO), {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                color32(crate::shell::theme::APP_BAR),
                0.0,
            );
            let mut row = ui.row(6.0, Padding::new(10.0, 10.0, 5.0, 5.0));
            // macOS reserves the leading strip for native window buttons.
            if cfg!(target_os = "macos") && !cfg!(target_arch = "wasm32") {
                row.spacer(vec2(68.0, 0.0));
            }
            let name = project_display_name(state.doc, state.runtime);
            let dirty = if state.runtime.dirty { "*" } else { "" };
            let label = format!("{name}{dirty}");
            let text_style = UiTextStyle {
                font: UiFont::proportional(11.0),
                color: color32(crate::shell::theme::TEXT_PRIMARY),
            };
            let text_width = row.measure_text(&label, &text_style, f32::INFINITY).x;
            let card_width = (text_width + 12.0 + 16.0 + 4.0).clamp(80.0, 240.0);
            let card_size = vec2(card_width, 18.0);
            let mut project = row.stack(Padding::ZERO);
            let project_hover = project.input().pointer_pos.is_some_and(|pointer| {
                Rect::from_min_size(Pos2::ZERO, card_size).contains(pointer)
            });
            project.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, card_size),
                if project_hover {
                    color32(crate::shell::theme::GRID)
                } else {
                    color32(crate::shell::theme::APP_BAR_CARD)
                },
                5.0,
            );
            project.paint_rect_stroke(
                Rect::from_min_size(Pos2::ZERO, card_size),
                color32(crate::shell::theme::GRID_STRONG),
                1.0,
                5.0,
            );
            project.label_with_style(label, text_style);
            project.set_min_size(card_size);
            let project_response = row.add_with_response(project, "app.project");
            if project_response.hovered() {
                let path = state
                    .runtime
                    .bundle_path
                    .as_ref()
                    .map_or_else(|| name.clone(), |path| path.display().to_string());
                notwig_ui::widgets::tooltip(&mut row, &project_response, &path);
            }
            let close_rect = Rect::from_min_size(
                Pos2::new(
                    project_response.rect.right() - 18.0,
                    project_response.rect.top() + 1.0,
                ),
                vec2(16.0, 16.0),
            );
            let close_point = row
                .input()
                .pointer_pos
                .is_some_and(|pointer| close_rect.contains(pointer));
            let mut close = row.stack(Padding::ZERO);
            if close_point {
                close.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, close_rect.size()),
                    color32(crate::shell::theme::GRID_STRONG),
                    3.0,
                );
            }
            close.label_centered(
                Icon::Close.glyph().to_string(),
                UiTextStyle {
                    font: UiFont::monospace(10.0),
                    color: if close_point {
                        color32(crate::shell::theme::TEXT_PRIMARY)
                    } else {
                        color32(crate::shell::theme::TEXT_MUTED)
                    },
                },
                close_rect.size(),
            );
            let close = row.overlay_with_response(close, close_rect, "app.close");
            if close.hovered() {
                notwig_ui::widgets::tooltip(&mut row, &close, "Close project");
            }
            if close.pressed() {
                state.ui.emit(UiIntent::CloseProject);
            }
            let title_style = UiTextStyle {
                font: UiFont {
                    family: UiFontFamily::Name("Geist Black".into()),
                    size: 14.0,
                },
                color: color32(crate::shell::theme::TEXT_PRIMARY),
            };
            let title_width = row.measure_text("NOTWIG", &title_style, f32::INFINITY).x;
            let mark_width = 14.0;
            let centered_start = width * 0.5 - (mark_width + 6.0 + title_width) * 0.5;
            let gap = (centered_start - 10.0 - card_width).max(0.0);
            row.spacer(vec2(gap, 0.0));
            ui_scope!(row.stack(Padding::new(0.0, 0.0, 2.0, 0.0)), {
                let mark = vec2(14.0, 14.0);
                row.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, mark),
                    UiColor::rgb(255, 255, 255),
                    3.0,
                );
                // The baseline mark is a solid square with no glyph.
                row.set_min_size(mark);
            });
            row.label_with_style("NOTWIG", title_style);
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::new(0.0, size.y - 1.0), vec2(width, 1.0)),
                UiColor::rgb(60, 60, 60),
                0.0,
            );
            ui.add(row);
            ui.set_min_size(size);
        });
    }
}
