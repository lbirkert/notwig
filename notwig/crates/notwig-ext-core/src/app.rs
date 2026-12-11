//! Root application shell extension definition.

use crate::PACK;
use crate::block_on;
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;
use ui_scope;

use crate::shell::ui_state::CoreUiState;

/// Draws the app shell through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait App {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the app shell.
#[teilbar_ext_point(PACK, App, count = 1)]
pub struct AppEp;

/// The single root extension. It draws the whole application directly via
/// extension calls; no host crate performs layout.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreApp;

impl App for CoreApp {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        root: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(root);
        let drawn = crate::core_ui_state::<CoreUiState<'_>, _>(|state| {
            let mut root = slot.take().expect("ui already taken");
            Some({
                let mut ui = root.column(0.0, Padding::ZERO);
                let available = ui.available_size();
                if let Ok(child) =
                    block_on(cx.extension(notwig_ext_core::AppBarEp).draw(ui.child()))
                {
                    ui.add(child);
                }
                if let Ok(child) =
                    block_on(cx.extension(notwig_ext_core::TopBarEp).draw(ui.child()))
                {
                    ui.add(child);
                }
                // The top bar row overshoots its visual 28px rect by 12px of padding;
                // rewind the cursor so the gap and body land on baseline rows.
                let overshoot = (ui.min_rect().bottom()
                    - crate::chrome::region::APP_BAR_HEIGHT
                    - crate::chrome::region::TOP_BAR_HEIGHT)
                    .max(0.0);
                let chrome_clip = ui.clip_rect();
                ui.translate_layout(vec2(0.0, -overshoot));
                ui.set_clip_rect(chrome_clip);
                let mut gap =
                    ui.child_sized(vec2(available.x, crate::chrome::region::TOP_GAP_HEIGHT));
                gap.set_min_size(vec2(available.x, crate::chrome::region::TOP_GAP_HEIGHT));
                gap.paint_rect_filled(
                    Rect::from_min_size(
                        Pos2::ZERO,
                        vec2(available.x, crate::chrome::region::TOP_GAP_HEIGHT),
                    ),
                    UiColor::rgba(0, 0, 0, 255),
                    0.0,
                );
                ui.add(gap);
                let body_height = (available.y
                    - crate::chrome::region::SHELL_TOP_HEIGHT
                    - crate::chrome::region::STATUS_BAR_HEIGHT)
                    .max(0.0);
                if state.ui.show_info {
                    ui_scope!(ui.row(0.0, Padding::ZERO), {
                        let sidebar_width = state.ui.sidebar_width.clamp(160.0, 520.0);
                        let sidebar_ui = ui.child_sized(vec2(sidebar_width, body_height));
                        let sidebar_ui =
                            block_on(cx.extension(notwig_ext_core::SidebarEp).draw(sidebar_ui))
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(crate::chrome::region::SIDEBAR_WIDTH, body_height),
                                    ))
                                });
                        ui.add(sidebar_ui);
                        let mut divider = ui.child_sized(vec2(6.0, body_height));
                        let divider_response = notwig_ui::widgets::resize_handle_axis(
                            &mut divider,
                            "sidebar.resize",
                            vec2(6.0, body_height),
                            false,
                        );
                        let divider_theme = Theme::default();
                        divider.paint_rect_filled(
                            Rect::from_min_size(Pos2::new(2.0, 0.0), vec2(1.0, body_height)),
                            divider_theme.grid,
                            0.0,
                        );
                        let divider_rect = divider.min_rect();
                        if divider_response.dragged() {
                            let width = (state.ui.sidebar_width + divider_response.drag_delta().x)
                                .clamp(80.0, 520.0);
                            if width < 120.0 {
                                state.ui.show_info = false;
                                state.ui.sidebar_width = 250.0;
                            } else {
                                state.ui.sidebar_width = width;
                            }
                        }
                        ui.add(divider);
                        if let Some(pointer) = ui.input().pointer_pos
                            && divider_rect.contains(pointer)
                        {
                            let theme = Theme::default();
                            let rect =
                                Rect::from_min_size(pointer + vec2(12.0, 12.0), vec2(150.0, 20.0));
                            let mut tip = ui.child_at(rect);
                            tip.paint_rect(
                                Rect::from_min_size(Pos2::ZERO, rect.size()),
                                Some(theme.panel_light),
                                Some((theme.grid_strong, 1.0)),
                                4.0,
                            );
                            tip.label_with_style(
                                "Drag left to collapse",
                                UiTextStyle {
                                    font: UiFont::proportional(11.0),
                                    color: theme.text,
                                },
                            );
                            ui.overlay(tip, rect);
                        }
                        let main_width = (available.x - sidebar_width - 6.0).max(1.0);
                        ui_scope!(ui.column(0.0, Padding::ZERO), {
                            let device_open = state.ui.currently_opened
                                == Some(crate::state::OpenedEditor::DeviceEditor);
                            let automation_open = state.ui.currently_opened
                                == Some(crate::state::OpenedEditor::AutomationEditor)
                                && state.ui.automation_editor.is_some();
                            let audio_open = state.ui.clip_editor.is_some() && !device_open;
                            let midi_open =
                                state.ui.midi_editor.is_some() && !audio_open && !device_open;
                            let extension_panel = state.ui.extension_bottom_panel.clone();
                            let stored_extension_height = if state.ui.extension_panel_height > 0.0 {
                                state.ui.extension_panel_height
                            } else {
                                crate::chrome::region::EXTENSION_PANEL_HEIGHT
                            };
                            let extension_height = if extension_panel.is_some() {
                                stored_extension_height
                                    .clamp(100.0, (body_height - 240.0).max(100.0))
                            } else {
                                0.0
                            };
                            let extension_handle_height =
                                if extension_panel.is_some() { 6.0 } else { 0.0 };
                            if extension_panel.is_some() {
                                state.ui.extension_panel_height = extension_height;
                            }
                            let editor_open =
                                device_open || automation_open || audio_open || midi_open;
                            let preferred_height = if device_open {
                                crate::chrome::region::DEVICE_EDITOR_HEIGHT
                            } else if automation_open {
                                crate::chrome::region::AUTOMATION_EDITOR_HEIGHT
                            } else if midi_open {
                                crate::chrome::region::MIDI_EDITOR_HEIGHT
                            } else {
                                crate::chrome::region::AUDIO_EDITOR_HEIGHT
                            };
                            let stored_height = if state.ui.editor_panel_height > 0.0 {
                                state.ui.editor_panel_height
                            } else {
                                preferred_height
                            };
                            let editor_height = if editor_open {
                                if body_height < 380.0 {
                                    body_height
                                } else {
                                    stored_height.clamp(
                                        120.0,
                                        (body_height
                                            - extension_height
                                            - extension_handle_height
                                            - 120.0)
                                            .max(120.0),
                                    )
                                }
                            } else {
                                0.0
                            };
                            let handle_height = if editor_height > 0.0 { 6.0 } else { 0.0 };
                            let arranger_height = (body_height
                                - editor_height
                                - handle_height
                                - extension_height
                                - extension_handle_height)
                                .max(0.0);
                            if arranger_height > 40.0 {
                                let arranger_ui = ui.child_sized(vec2(main_width, arranger_height));
                                let arranger_ui = block_on(
                                    cx.extension(notwig_ext_core::ArrangerEp).draw(arranger_ui),
                                )
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, arranger_height),
                                    ))
                                });
                                ui.add(arranger_ui);
                            }
                            if editor_height > 0.0 {
                                let mut handle = ui.child_sized(vec2(main_width, handle_height));
                                let handle_response = notwig_ui::widgets::resize_handle_axis(
                                    &mut handle,
                                    "editor.panel.resize",
                                    vec2(main_width, handle_height),
                                    true,
                                );
                                if handle_response.dragged() {
                                    state.ui.editor_panel_height = (state.ui.editor_panel_height
                                        - handle_response.drag_delta().y)
                                        .clamp(
                                            120.0,
                                            (body_height - extension_height - 120.0).max(120.0),
                                        );
                                }
                                notwig_ui::widgets::tooltip(
                                    &mut handle,
                                    &handle_response,
                                    "Drag down to close",
                                );
                                ui.add(handle);
                                let editor_ui = if automation_open {
                                    let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                    block_on(
                                        cx.extension(notwig_ext_core::AutomationEditorEp)
                                            .draw(editor_ui),
                                    )
                                    .unwrap_or_else(|_| {
                                        ui.child_at(egui::Rect::from_min_size(
                                            egui::Pos2::ZERO,
                                            vec2(main_width, editor_height),
                                        ))
                                    })
                                } else if device_open {
                                    let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                    block_on(
                                        cx.extension(notwig_ext_core::DeviceEditorEp)
                                            .draw(editor_ui),
                                    )
                                    .unwrap_or_else(|_| {
                                        ui.child_at(egui::Rect::from_min_size(
                                            egui::Pos2::ZERO,
                                            vec2(main_width, editor_height),
                                        ))
                                    })
                                } else if audio_open {
                                    let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                    block_on(
                                        cx.extension(notwig_ext_core::AudioEditorEp)
                                            .draw(editor_ui),
                                    )
                                    .unwrap_or_else(|_| {
                                        ui.child_at(egui::Rect::from_min_size(
                                            egui::Pos2::ZERO,
                                            vec2(main_width, editor_height),
                                        ))
                                    })
                                } else if midi_open {
                                    let editor_ui = ui.child_sized(vec2(main_width, editor_height));
                                    block_on(
                                        cx.extension(notwig_ext_core::MidiEditorEp).draw(editor_ui),
                                    )
                                    .unwrap_or_else(|_| {
                                        ui.child_at(egui::Rect::from_min_size(
                                            egui::Pos2::ZERO,
                                            vec2(main_width, editor_height),
                                        ))
                                    })
                                } else {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, editor_height),
                                    ))
                                };
                                ui.add(editor_ui);
                            }
                            if extension_panel.is_some() {
                                let mut handle =
                                    ui.child_sized(vec2(main_width, extension_handle_height));
                                let handle_response = notwig_ui::widgets::resize_handle_axis(
                                    &mut handle,
                                    "extension.panel.resize",
                                    vec2(main_width, extension_handle_height),
                                    true,
                                );
                                if handle_response.dragged() {
                                    state.ui.extension_panel_height = (extension_height
                                        - handle_response.drag_delta().y)
                                        .clamp(100.0, (body_height - 240.0).max(100.0));
                                }
                                notwig_ui::widgets::tooltip(
                                    &mut handle,
                                    &handle_response,
                                    "Drag down to close",
                                );
                                ui.add(handle);
                            }
                            if extension_panel.is_some() {
                                let panel_ui = ui.child_sized(vec2(main_width, extension_height));
                                let panel_ui = block_on(
                                    cx.extension(notwig_ext_core::ExtensionBottomPanelEp)
                                        .draw(panel_ui),
                                )
                                .unwrap_or_else(|_| {
                                    ui.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, extension_height),
                                    ))
                                });
                                ui.add(panel_ui);
                            }
                        });
                    });
                } else {
                    let arranger_ui = ui.child_sized(vec2(available.x, body_height));
                    let arranger_ui =
                        block_on(cx.extension(notwig_ext_core::ArrangerEp).draw(arranger_ui))
                            .unwrap_or_else(|_| {
                                ui.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(available.x, body_height),
                                ))
                            });
                    ui.add(arranger_ui);
                }
                // The body panes overflow their allocated rect by a few pixels in
                // flow; rewind so the status bar begins on the baseline row.
                let body_overflow = (ui.min_rect().bottom()
                    - crate::chrome::region::SHELL_TOP_HEIGHT
                    - body_height)
                    .max(0.0);
                let body_clip = ui.clip_rect();
                ui.translate_layout(vec2(0.0, -body_overflow));
                ui.set_clip_rect(body_clip);
                if let Ok(child) =
                    block_on(cx.extension(notwig_ext_core::StatusBarEp).draw(ui.child()))
                {
                    ui.add(child);
                }
                if let Ok(child) = block_on(
                    cx.extension(notwig_ext_core::CommandPaletteEp)
                        .draw(ui.child()),
                ) {
                    ui.add(child);
                }
                crate::chrome::region::overlays(&mut ui, state);
                if let Ok(child) =
                    block_on(cx.extension(notwig_ext_core::WindowsEp).draw(ui.child()))
                {
                    ui.add(child);
                }
                root.add(ui);
                root
            })
        });
        Ok(drawn
            .flatten()
            .unwrap_or_else(|| slot.take().expect("ui was not taken")))
    }
}

/// Registers the app shell point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.adds(AppEp, || CoreApp);
}
