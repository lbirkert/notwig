//! Root application extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::{
    AppBarEp, ArrangerEp, AudioEditorEp, AutomationEditorEp, CommandPaletteEp, DeviceBrowserEp,
    DeviceEditorEp, ExtensionBottomPanelEp, MidiEditorEp, OverlaysEp, SidebarEp, StatusBarEp,
    TopBarEp, UI_PACK, WindowsEp,
};
use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;
use crate::state::OpenedEditor;
use crate::theme;

/// Draws the complete application shell through the named UI extension points.
#[teilbar_ext_trait]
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

#[teilbar_ext_point(UI_PACK, App, count = 1)]
pub struct AppEp;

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

        cx.extension(AppBarEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(TopBarEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(StatusBarEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(SidebarEp).draw(cx, ui, ctx, doc, runtime)?;

        if ui.extension_bottom_panel.is_some() {
            cx.extension(ExtensionBottomPanelEp)
                .draw(cx, ui, ctx, doc, runtime)?;
        } else {
            match ui.currently_opened {
                Some(OpenedEditor::DeviceEditor) => {
                    cx.extension(DeviceEditorEp)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                Some(OpenedEditor::MidiEditor) => {
                    cx.extension(MidiEditorEp).draw(cx, ui, ctx, doc, runtime)?;
                }
                Some(OpenedEditor::ClipEditor) => {
                    cx.extension(AudioEditorEp)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                Some(OpenedEditor::AutomationEditor) => {
                    cx.extension(AutomationEditorEp)
                        .draw(cx, ui, ctx, doc, runtime)?;
                }
                None => {}
            }
        }

        cx.extension(DeviceBrowserEp)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(CommandPaletteEp)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(ArrangerEp).draw(cx, ui, ctx, doc, runtime)?;
        let device_editor = cx.extension(DeviceEditorEp);
        device_editor.draw_drag_preview(cx, ui, ctx, doc, runtime)?;
        device_editor.finish_drag(cx, ui, ctx, doc, runtime)?;
        cx.extension(WindowsEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(OverlaysEp).draw(cx, ui, ctx, doc, runtime)?;

        Ok(std::mem::take(&mut ui.intents))
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.adds(AppEp, || std::sync::Arc::new(CoreApp));
}
