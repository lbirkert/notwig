//! Extension-based composition of the legacy egui shell.
//!
//! The host invokes [`ShellView`] through Teilbar. The shell extension then
//! calls the smaller region extensions for each pane, window, and overlay so
//! drawing follows the extension architecture instead of one monolithic
//! `NotwigUi::show` call.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig, teilbar_ext_key,
    teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

use super::NotwigUi;
use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::theme;

/// Pack configuration for the UI region extensions.
pub const UI_PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.ui",
    name: "Notwig UI",
    author: "notwig",
};

/// Root shell drawing extension.
#[teilbar_ext_trait]
pub trait ShellView {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<Vec<UiIntent>, ExtensionError>;
}

/// Root shell point invoked by the host.
#[teilbar_ext_point(UI_PACK, ShellView, count = 1)]
pub struct ShellViewEp;

/// One independently registered UI region.
#[teilbar_ext_trait]
pub trait UiRegion {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

/// Key selector for one named UI region.
#[teilbar_ext_key(UiRegion)]
pub struct UiRegionKey<'a>(&'a str);

const APP_BAR: &str = "app_bar";
const TOP_BAR: &str = "top_bar";
const STATUS_BAR: &str = "status_bar";
const INFO_PANEL: &str = "info_panel";
const BOTTOM_PANEL: &str = "bottom_panel";
const DEVICE_BROWSER: &str = "device_browser";
const COMMAND_PALETTE: &str = "command_palette";
const ARRANGER: &str = "arranger";
const DEVICE_DRAG_PREVIEW: &str = "device_drag_preview";
const FINISH_DEVICE_DRAG: &str = "finish_device_drag";
const SETTINGS: &str = "settings";
const DSP: &str = "dsp";
const RENDER: &str = "render";
const PROJECT_PICKER: &str = "project_picker";
const NOTIFICATIONS: &str = "notifications";
const HELP: &str = "help";
const OVERLAYS: &str = "overlays";
const NOTIFICATION_OVERLAY: &str = "notification_overlay";

fn require_region(cx: &ExtensionContext, key: &str) -> Result<UiRegionHandle, ExtensionError> {
    cx.try_extension(UiRegionKey(key))
        .ok_or_else(|| ExtensionError::new(format!("missing UI region extension: {key}")))
}

struct ShellViewImpl;

impl ShellView for ShellViewImpl {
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

        for region in [
            APP_BAR,
            TOP_BAR,
            STATUS_BAR,
            INFO_PANEL,
            BOTTOM_PANEL,
            DEVICE_BROWSER,
            COMMAND_PALETTE,
            ARRANGER,
            DEVICE_DRAG_PREVIEW,
            FINISH_DEVICE_DRAG,
            SETTINGS,
            DSP,
            RENDER,
            PROJECT_PICKER,
            NOTIFICATIONS,
            HELP,
            OVERLAYS,
            NOTIFICATION_OVERLAY,
        ] {
            require_region(cx, region)?.draw(ui, ctx, doc, runtime)?;
        }
        Ok(std::mem::take(&mut ui.intents))
    }
}

struct AppBar;
impl UiRegion for AppBar {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        _ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        NotwigUi::app_bar(ctx, doc, runtime);
        Ok(())
    }
}

struct TopBar;
impl UiRegion for TopBar {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.top_bar(ctx, doc, runtime);
        Ok(())
    }
}

struct StatusBar;
impl UiRegion for StatusBar {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.status_bar(ctx, doc, runtime);
        Ok(())
    }
}

struct InfoPanel;
impl UiRegion for InfoPanel {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.info_panel(ctx, doc, runtime);
        Ok(())
    }
}

struct BottomPanel;
impl UiRegion for BottomPanel {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if let Some(panel_id) = ui.extension_bottom_panel.clone() {
            ui.extension_bottom_panel_panel(ctx, doc, runtime, &panel_id);
        } else if let Some(editor) = ui.currently_opened
            && let Some(panel) = crate::views::panel_registry::core_bottom_panel(editor)
        {
            (panel.render)(ui, ctx, doc, runtime);
        }
        Ok(())
    }
}

struct DeviceBrowser;
impl UiRegion for DeviceBrowser {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.device_browser_window(ctx, doc, runtime);
        Ok(())
    }
}

struct CommandPalette;
impl UiRegion for CommandPalette {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.command_palette_window(ctx, doc, runtime);
        Ok(())
    }
}

struct Arranger;
impl UiRegion for Arranger {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        notwig_ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| notwig_ui.arranger_view(ui, doc, runtime));
        Ok(())
    }
}

struct DeviceDragPreview;
impl UiRegion for DeviceDragPreview {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.draw_device_drag_preview(ctx, doc);
        Ok(())
    }
}

struct FinishDeviceDrag;
impl UiRegion for FinishDeviceDrag {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.finish_device_drag(ctx, doc);
        Ok(())
    }
}

struct Settings;
impl UiRegion for Settings {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.settings_open {
            ui.settings_window(ctx, runtime);
        }
        Ok(())
    }
}

struct Dsp;
impl UiRegion for Dsp {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.dsp_open {
            ui.dsp_window(ctx, runtime);
        }
        Ok(())
    }
}

struct Render;
impl UiRegion for Render {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.render_open {
            ui.render_window(ctx, doc);
        }
        Ok(())
    }
}

struct ProjectPicker;
impl UiRegion for ProjectPicker {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.project_picker_window(ctx, runtime);
        Ok(())
    }
}

struct Notifications;
impl UiRegion for Notifications {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.show_notifications {
            ui.notifications_window(ctx);
        }
        Ok(())
    }
}

struct Help;
impl UiRegion for Help {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.show_help {
            ui.help_window(ctx);
        }
        Ok(())
    }
}

struct Overlays;
impl UiRegion for Overlays {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if runtime.engine_crashed {
            ui.engine_crash_overlay(ctx);
        }
        if runtime.audio_device_lost {
            ui.audio_device_lost_overlay(ctx, runtime);
        }
        if let Some(progress) = ui.render_progress {
            ui.render_progress_overlay(ctx, progress);
        }
        Ok(())
    }
}

struct NotificationOverlay;
impl UiRegion for NotificationOverlay {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.notification_overlay(ctx);
        Ok(())
    }
}

/// Registers the shell and all region extensions.
#[teilbar_ext_pack(UI_PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.defines(ShellViewEp);
    pack.adds(ShellViewEp, || ShellViewImpl);
    pack.adds(UiRegionKey(APP_BAR), || AppBar);
    pack.adds(UiRegionKey(TOP_BAR), || TopBar);
    pack.adds(UiRegionKey(STATUS_BAR), || StatusBar);
    pack.adds(UiRegionKey(INFO_PANEL), || InfoPanel);
    pack.adds(UiRegionKey(BOTTOM_PANEL), || BottomPanel);
    pack.adds(UiRegionKey(DEVICE_BROWSER), || DeviceBrowser);
    pack.adds(UiRegionKey(COMMAND_PALETTE), || CommandPalette);
    pack.adds(UiRegionKey(ARRANGER), || Arranger);
    pack.adds(UiRegionKey(DEVICE_DRAG_PREVIEW), || DeviceDragPreview);
    pack.adds(UiRegionKey(FINISH_DEVICE_DRAG), || FinishDeviceDrag);
    pack.adds(UiRegionKey(SETTINGS), || Settings);
    pack.adds(UiRegionKey(DSP), || Dsp);
    pack.adds(UiRegionKey(RENDER), || Render);
    pack.adds(UiRegionKey(PROJECT_PICKER), || ProjectPicker);
    pack.adds(UiRegionKey(NOTIFICATIONS), || Notifications);
    pack.adds(UiRegionKey(HELP), || Help);
    pack.adds(UiRegionKey(OVERLAYS), || Overlays);
    pack.adds(UiRegionKey(NOTIFICATION_OVERLAY), || NotificationOverlay);
}
