//! Application bar extension definition.

use crate::PACK;
use crate::app::APP_BAR_HEIGHT;
use crate::shell::intent::UiIntent;
use crate::state::ProjectRuntimeView;
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ProjectDoc;
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::{Sense, UiBuilder, UiViewportCommand};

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
        let doc = crate::state::take::<notwig_core::ProjectDoc>(cx);
        let project = crate::state::take::<crate::state::ProjectRuntimeView>(cx);
        let mut shell = crate::state::take::<crate::state::AppShellState>(cx);
        self.draw_pane(&mut ui, &mut shell, &doc, &project, cx.platform());
        crate::state::store(cx, shell);
        Ok(ui)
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
    fn draw_pane(
        &self,
        ui: &mut UiBuilder,
        state: &mut crate::state::AppShellState,
        doc: &ProjectDoc,
        project: &ProjectRuntimeView,
        platform: ExtensionPlatform,
    ) {
        let width = ui.available_size().x;

        let size = vec2(width, APP_BAR_HEIGHT);
        ui_scope!(ui.stack(Padding::ZERO), {
            let drag_id = ui.next_auto_id();
            let drag = ui.interact_at(
                drag_id,
                Rect::from_min_size(Pos2::ZERO, size),
                Sense::CLICK_AND_DRAG,
            );
            if !cfg!(target_arch = "wasm32") {
                if drag.drag_started() {
                    ui.request_viewport(UiViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let maximized = ui.input().viewport_maximized.unwrap_or(false);
                    ui.request_viewport(UiViewportCommand::SetMaximized(!maximized));
                }
            }
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                color32(crate::shell::theme::APP_BAR),
                0.0,
            );
            ui_scope!(ui.row(6.0, Padding::new(10.0, 10.0, 5.0, 5.0)), {
                // macOS reserves the leading strip for native window buttons.
                if platform.is_macos() {
                    ui.spacer(vec2(68.0, 0.0));
                }
                let name = project_display_name(doc, project);
                let dirty = if project.dirty { "*" } else { "" };
                let label = format!("{name}{dirty}");
                let text_style = UiTextStyle {
                    font: UiFont::proportional(11.0),
                    color: color32(crate::shell::theme::TEXT_PRIMARY),
                };
                let text_width = ui.measure_text(&label, &text_style, f32::INFINITY).x;
                let card_width = (text_width + 12.0 + 16.0 + 4.0).clamp(80.0, 240.0);
                let card_size = vec2(card_width, 18.0);
                let mut project_card = ui.stack(Padding::ZERO);
                let project_hover = project_card.input().pointer_pos.is_some_and(|pointer| {
                    Rect::from_min_size(Pos2::ZERO, card_size).contains(pointer)
                });
                project_card.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, card_size),
                    if project_hover {
                        color32(crate::shell::theme::GRID)
                    } else {
                        color32(crate::shell::theme::APP_BAR_CARD)
                    },
                    5.0,
                );
                project_card.paint_rect_stroke(
                    Rect::from_min_size(Pos2::ZERO, card_size),
                    color32(crate::shell::theme::GRID_STRONG),
                    1.0,
                    5.0,
                );
                project_card.label_with_style(label, text_style);
                project_card.set_min_size(card_size);
                let project_response = ui.add_with_response(project_card, "app.project");
                if project_response.hovered() {
                    let path = project
                        .bundle_path
                        .as_ref()
                        .map_or_else(|| name.clone(), |path| path.display().to_string());
                    notwig_ui::widgets::tooltip(ui, &project_response, &path);
                }
                let close_rect = Rect::from_min_size(
                    Pos2::new(
                        project_response.rect.right() - 18.0,
                        project_response.rect.top() + 1.0,
                    ),
                    vec2(16.0, 16.0),
                );
                let close_point = ui
                    .input()
                    .pointer_pos
                    .is_some_and(|pointer| close_rect.contains(pointer));
                let mut close = ui.stack(Padding::ZERO);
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
                let close = ui.overlay_with_response(close, close_rect, "app.close");
                if close.hovered() {
                    notwig_ui::widgets::tooltip(ui, &close, "Close project");
                }
                if close.pressed() {
                    state.emit(UiIntent::CloseProject);
                }
                let title_style = UiTextStyle {
                    font: UiFont {
                        family: UiFontFamily::Name("Geist Black".into()),
                        size: 14.0,
                    },
                    color: color32(crate::shell::theme::TEXT_PRIMARY),
                };
                let title_width = ui.measure_text("NOTWIG", &title_style, f32::INFINITY).x;
                let mark_width = 14.0 * notwig_ui::shell_widgets::brand::aspect_ratio(true);
                let centered_start = width * 0.5 - (mark_width + 6.0 + title_width) * 0.5;
                let gap = (centered_start - 10.0 - card_width).max(0.0);
                ui.spacer(vec2(gap, 0.0));
                ui_scope!(ui.stack(Padding::new(0.0, 0.0, 2.0, 0.0)), {
                    let mark = vec2(mark_width, 14.0);
                    ui.paint_image(
                        Rect::from_min_size(Pos2::ZERO, mark),
                        notwig_ui::shell_widgets::brand::DARK_TEXTURE,
                        UiColor::rgb(255, 255, 255),
                    );
                    ui.set_min_size(mark);
                });
                ui.label_with_style("NOTWIG", title_style);
                ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::new(0.0, size.y - 1.0), vec2(width, 1.0)),
                    UiColor::rgb(60, 60, 60),
                    0.0,
                );
            });
            ui.set_min_size(size);
        });
    }
}
