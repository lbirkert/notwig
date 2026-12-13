//! Root application shell extension definition.

use crate::PACK;
use egui::emath::vec2;
use notwig_ui::ui_layout::Padding;
use teilbar::prelude::*;
use ui_scope;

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
        let mut root = root;
        let trace = cx.call_trace();
        let doc = cx.extension(crate::AppDocumentEp).get().await?;
        let transport = cx.extension(crate::AppTransportEp).get().await?;
        let audio_files = cx.extension(crate::AppAudioFilesEp).get().await?;
        let clipboard = cx.extension(crate::AppClipboardEp).get().await?;
        let dsp = cx.extension(crate::AppDspEp).get().await?;
        let audio_settings = cx.extension(crate::AppAudioSettingsEp).get().await?;
        let mut ui = crate::state::AppUiState {
            shell: cx.extension(crate::AppShellEp).get().await?,
            timeline: cx.extension(crate::AppTimelineEp).get().await?,
            editors: cx.extension(crate::AppEditorEp).get().await?,
            commands: cx.extension(crate::AppCommandEp).get().await?,
            settings: cx.extension(crate::AppSettingsEp).get().await?,
            render: cx.extension(crate::AppRenderEp).get().await?,
            project_picker: cx.extension(crate::AppProjectPickerEp).get().await?,
            analyzer: cx.extension(crate::AppAnalyzerEp).get().await?,
            debug: cx.extension(crate::AppDebugEp).get().await?,
        };
        ui.prepare_frame(
            &mut root,
            &doc,
            &audio_files,
            &clipboard,
            &transport,
            &dsp,
            &audio_settings,
        );
        let opened_editor = ui.shell.currently_opened;
        let clip_editor = ui.editors.clip_editor.is_some();
        let midi_editor = ui.editors.midi_editor.is_some();
        let automation_editor = ui.editors.automation_editor.is_some();
        let extension_panel = ui.shell.extension_bottom_panel.clone();
        let _ = (
            &ui,
            &opened_editor,
            &clip_editor,
            &midi_editor,
            &automation_editor,
        );
        cx.extension(crate::AppShellEp)
            .set(ui.shell.clone())
            .await?;
        cx.extension(crate::AppTimelineEp)
            .set(ui.timeline.clone())
            .await?;
        cx.extension(crate::AppEditorEp)
            .set(ui.editors.clone())
            .await?;
        cx.extension(crate::AppCommandEp)
            .set(ui.commands.clone())
            .await?;
        cx.extension(crate::AppSettingsEp)
            .set(ui.settings.clone())
            .await?;
        cx.extension(crate::AppRenderEp)
            .set(ui.render.clone())
            .await?;
        cx.extension(crate::AppProjectPickerEp)
            .set(ui.project_picker.clone())
            .await?;
        cx.extension(crate::AppAnalyzerEp)
            .set(ui.analyzer.clone())
            .await?;
        cx.extension(crate::AppDebugEp)
            .set(ui.debug.clone())
            .await?;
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
                let mut shell = cx.extension(crate::AppShellEp).get().await?;
                let mut debug = cx.extension(crate::AppDebugEp).get().await?;
                let engine = cx.extension(crate::AppEngineEp).get().await?;
                let render_progress = cx
                    .extension(crate::AppRenderEp)
                    .get()
                    .await?
                    .render_progress;
                crate::app::layout::overlays(
                    root,
                    &mut shell,
                    render_progress,
                    &engine,
                );
                let trace_entries = trace
                    .as_ref()
                    .map_or_else(Vec::new, |trace| trace.entries());
                crate::app::layout::debug_viewer(root, &mut debug, &trace_entries);
                cx.extension(crate::AppShellEp).set(shell).await?;
                cx.extension(crate::AppDebugEp).set(debug).await?;
                let window_ui = root.child_at(root.clip_rect());
                if let Ok(child) = cx
                    .extension(notwig_ext_core::WindowsEp)
                    .draw(window_ui)
                    .await
                {
                    root.add(child);
                }
            });
        }
        if let Some(trace) = &trace {
            trace.begin_frame();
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
