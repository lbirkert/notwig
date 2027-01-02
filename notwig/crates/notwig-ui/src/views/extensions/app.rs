//! Root application extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use super::{
    AppBarKey, ArrangerKey, AudioEditorKey, AutomationEditorKey, CommandPaletteKey,
    DeviceBrowserKey, DeviceEditorKey, ExtensionBottomPanelKey, MidiEditorKey, OverlaysKey,
    SidebarKey, StatusBarKey, TopBarKey, WindowsKey,
};
use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;
use crate::state::OpenedEditor;
use crate::theme;

/// Draws the complete application shell through the named UI extension points.
pub trait App {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<Vec<UiIntent>, ExtensionError>;
}

#[teilbar_ext_key(App)]
pub struct AppKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreApp;

impl App for CoreApp {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<Vec<UiIntent>, ExtensionError> {
        if !ui.initialized {
            theme::apply(ctx);
            ui.initialized = true;
        }
        ui.intents.clear();
        if let Some(pos) = ctx.input(|input| input.pointer.hover_pos()) {
            ui.last_pointer = Some(pos);
        }
        if let Some(pos) = ui.platform_pointer {
            ui.last_pointer = Some(pos);
        }
        ui.sanitize(doc);
        ui.clip_origins = doc
            .arranger
            .clips
            .values()
            .map(|clip| (clip.id, (clip.id, clip.track_id, clip.range)))
            .collect();
        ui.last_track_rows = std::mem::take(&mut ui.track_rows);
        ui.handle_dropped_files(ctx, doc);
        ui.update_drag_preview(ctx, doc, runtime);
        ui.track_rows.clear();
        if let Some(command) = ui.pending_builtin_command.take() {
            ui.handle_shortcuts_inner(ctx, doc, runtime, Some(command));
        } else {
            ui.handle_shortcuts(ctx, doc, runtime);
        }
        ui.extension_panel_keyboard = false;

        cx.extension(AppBarKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(TopBarKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(StatusBarKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(SidebarKey).draw(cx, ui, ctx, doc, runtime)?;

        if ui.extension_bottom_panel.is_some() {
            cx.extension(ExtensionBottomPanelKey)
                .draw(cx, ui, ctx, doc, runtime)?;
        } else {
            match ui.currently_opened {
                Some(OpenedEditor::DeviceEditor) => {
                    cx.extension(DeviceEditorKey)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                Some(OpenedEditor::MidiEditor) => {
                    cx.extension(MidiEditorKey)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                Some(OpenedEditor::ClipEditor) => {
                    cx.extension(AudioEditorKey)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                Some(OpenedEditor::AutomationEditor) => {
                    cx.extension(AutomationEditorKey)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                None => {}
            }
        }

        cx.extension(DeviceBrowserKey)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(CommandPaletteKey)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(ArrangerKey).draw(cx, ui, ctx, doc, runtime)?;
        let device_editor = cx.extension(DeviceEditorKey);
        device_editor.draw_drag_preview(cx, ui, ctx, doc, runtime)?;
        device_editor.finish_drag(cx, ui, ctx, doc, runtime)?;
        cx.extension(WindowsKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(OverlaysKey).draw(cx, ui, ctx, doc, runtime)?;

        Ok(std::mem::take(&mut ui.intents))
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(AppKey, || std::sync::Arc::new(CoreApp));
}
