//! Root application shell extension definition.

use crate::PACK;
use egui::emath::vec2;
use notwig_ui::ui_layout::Padding;
use teilbar::prelude::*;
use ui_scope;

use crate::state::OpenedEditor;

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
        let (opened_editor, clip_editor, midi_editor, automation_editor, extension_panel): (
            Option<OpenedEditor>,
            bool,
            bool,
            bool,
            Option<String>,
        ) = {
            let mut app_data = cx.extension(crate::AppStateEp).get().await?;
            let host = cx
                .state::<crate::HostUiContext>()
                .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
            host.with_frame(|frame| -> Result<_, crate::ExtensionError> {
                let mut state = crate::state::CoreUiState {
                    ui: &mut app_data,
                    doc: &frame.doc,
                    runtime: &frame.runtime,
                    ctx: &frame.ctx,
                };
                Ok((
                    state.ui.currently_opened,
                    state.ui.clip_editor.is_some(),
                    state.ui.midi_editor.is_some(),
                    state.ui.automation_editor.is_some(),
                    state.ui.extension_bottom_panel.clone(),
                ))
            })
            .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??
        };

        let mut root = root;
        {
            ui_scope!(root.column(0.0, Padding::ZERO), {
                let available = root.available_size();
                if let Ok(child) = cx
                    .extension(notwig_ext_core::AppBarEp)
                    .draw(root.child())
                    .await
                {
                    root.add(child);
                }
                if let Ok(child) = cx
                    .extension(notwig_ext_core::TopBarEp)
                    .draw(root.child())
                    .await
                {
                    root.add(child);
                }
                let body_height = (available.y
                    - crate::APP_BAR_HEIGHT
                    - crate::TOP_BAR_HEIGHT
                    - crate::STATUS_BAR_HEIGHT)
                    .max(0.0);

                ui_scope!(root.row(0.0, Padding::ZERO), {
                    let sidebar_ui = root.child_sized(vec2(crate::SIDEBAR_WIDTH, body_height));
                    let sidebar_ui = cx
                        .extension(notwig_ext_core::SidebarEp)
                        .draw(sidebar_ui)
                        .await
                        .unwrap_or_else(|_| {
                            root.child_at(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                vec2(crate::SIDEBAR_WIDTH, body_height),
                            ))
                        });
                    root.add(sidebar_ui);

                    let main_width = (available.x - crate::SIDEBAR_WIDTH).max(1.0);
                    ui_scope!(root.column(0.0, Padding::ZERO), {
                        let device_open =
                            opened_editor == Some(crate::state::OpenedEditor::DeviceEditor);
                        let automation_open = opened_editor
                            == Some(crate::state::OpenedEditor::AutomationEditor)
                            && automation_editor;
                        let audio_open = clip_editor && !device_open;
                        let midi_open = midi_editor && !audio_open && !device_open;
                        let extension_height = if extension_panel.is_some() {
                            crate::EXTENSION_PANEL_HEIGHT.min(body_height)
                        } else {
                            0.0
                        };
                        let editor_height = if device_open {
                            crate::DEVICE_EDITOR_HEIGHT.min(body_height - extension_height)
                        } else if automation_open || audio_open || midi_open {
                            crate::AUDIO_EDITOR_HEIGHT.min(body_height - extension_height)
                        } else {
                            0.0
                        };
                        let arranger_height =
                            (body_height - editor_height - extension_height).max(0.0);

                        let arranger_ui = root.child_sized(vec2(main_width, arranger_height));
                        let arranger_ui = cx
                            .extension(notwig_ext_core::ArrangerEp)
                            .draw(arranger_ui)
                            .await
                            .unwrap_or_else(|_| {
                                root.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(main_width, arranger_height),
                                ))
                            });
                        root.add(arranger_ui);

                        if editor_height > 0.0 {
                            let editor_ui = root.child_sized(vec2(main_width, editor_height));
                            let fallback = || {
                                root.child_at(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(main_width, editor_height),
                                ))
                            };
                            let editor_ui = if automation_open {
                                cx.extension(notwig_ext_core::AutomationEditorEp)
                                    .draw(editor_ui)
                                    .await
                                    .unwrap_or_else(|_| fallback())
                            } else if device_open {
                                cx.extension(notwig_ext_core::DeviceEditorEp)
                                    .draw(editor_ui)
                                    .await
                                    .unwrap_or_else(|_| fallback())
                            } else if audio_open {
                                cx.extension(notwig_ext_core::AudioEditorEp)
                                    .draw(editor_ui)
                                    .await
                                    .unwrap_or_else(|_| fallback())
                            } else if midi_open {
                                cx.extension(notwig_ext_core::MidiEditorEp)
                                    .draw(editor_ui)
                                    .await
                                    .unwrap_or_else(|_| fallback())
                            } else {
                                fallback()
                            };
                            root.add(editor_ui);
                        }

                        if extension_panel.is_some() {
                            let panel_ui = root.child_sized(vec2(main_width, extension_height));
                            let panel_ui = cx
                                .extension(notwig_ext_core::ExtensionBottomPanelEp)
                                .draw(panel_ui)
                                .await
                                .unwrap_or_else(|_| {
                                    root.child_at(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        vec2(main_width, extension_height),
                                    ))
                                });
                            root.add(panel_ui);
                        }
                    });
                });

                if let Ok(child) = cx
                    .extension(notwig_ext_core::StatusBarEp)
                    .draw(root.child())
                    .await
                {
                    root.add(child);
                }
                if let Ok(child) = cx
                    .extension(notwig_ext_core::CommandPaletteEp)
                    .draw(root.child())
                    .await
                {
                    root.add(child);
                }
                let mut app_data = cx.extension(crate::AppStateEp).get().await?;
                let host = cx
                    .state::<crate::HostUiContext>()
                    .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
                host.with_frame(|frame| -> Result<_, crate::ExtensionError> {
                    let mut state = crate::state::CoreUiState {
                        ui: &mut app_data,
                        doc: &frame.doc,
                        runtime: &frame.runtime,
                        ctx: &frame.ctx,
                    };
                    crate::app::layout::overlays(root, &mut state);
                    Ok(())
                })
                .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??;
                cx.extension(crate::AppStateEp).set(app_data).await?;
                if let Ok(child) = cx
                    .extension(notwig_ext_core::WindowsEp)
                    .draw(root.child())
                    .await
                {
                    root.add(child);
                }
            });
        }
        Ok(root)
    }
}

/// Registers the app shell point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.adds(AppEp, || CoreApp);
}

mod layout;
mod windows;
pub use layout::*;
pub use windows::*;
