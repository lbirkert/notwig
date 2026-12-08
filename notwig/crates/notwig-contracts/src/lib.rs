//! Notwig domain contracts expressed as Teilbar extension points.
//!
//! These traits live here rather than in Teilbar because their payloads are
//! Notwig domain types. The runtime, loader, scheduler, and wire protocol all
//! come from `teilbar-ext`.

use notwig_core::extension_command::{CommandContext, CommandDescriptor, CommandEffect};
use teilbar_ext::{Cx, ExtensionError, ExtensionPackConfig};
use teilbar_ext::{teilbar_ext_point, teilbar_ext_trait};

pub use notwig_core::{extension_audio, extension_bottom, extension_command};

pub mod device;
pub use teilbar_ext;

/// Core owner identity. Core registrations use the same point ids as packages.
pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.core",
    name: "Notwig Core",
    author: "notwig",
};

/// Commands contributed by extensions and by the built-in catalog.
#[teilbar_ext_trait]
pub trait Command {
    async fn descriptor(&self, cx: &Cx) -> Result<CommandDescriptor, ExtensionError>;

    async fn execute(
        &self,
        cx: &Cx,
        context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError>;
}

/// Stable host point id for commands, preserved from the previous system.
#[teilbar_ext_point(PACK, Command, id = "notwig.commands", count = 0..)]
pub struct CommandsEp;

/// Root application shell drawn through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait App {
    async fn draw(
        &self,
        cx: &Cx,
        ui: notwig_ui::UiBuilder,
    ) -> Result<notwig_ui::UiBuilder, ExtensionError>;
}

/// Stable host point id for the application shell.
#[teilbar_ext_point(PACK, App, id = "notwig.app", count = 1)]
pub struct AppEp;

/// Sidebar region drawn through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Sidebar {
    async fn draw(
        &self,
        cx: &Cx,
        ui: notwig_ui::UiBuilder,
    ) -> Result<notwig_ui::UiBuilder, ExtensionError>;
}

/// Stable host point id for the sidebar.
#[teilbar_ext_point(PACK, Sidebar, id = "notwig.sidebar", count = 1)]
pub struct SidebarEp;

/// Arranger region drawn through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Arranger {
    async fn draw(
        &self,
        cx: &Cx,
        ui: notwig_ui::UiBuilder,
    ) -> Result<notwig_ui::UiBuilder, ExtensionError>;
}

/// Stable host point id for the arranger.
#[teilbar_ext_point(PACK, Arranger, id = "notwig.arranger", count = 1)]
pub struct ArrangerEp;

/// Bottom region of the audio editor, drawn through a `UiBuilder`.
#[teilbar_ext_trait]
pub trait AudioEditorBottomPanel {
    async fn draw(
        &self,
        cx: &Cx,
        ui: notwig_ui::UiBuilder,
    ) -> Result<notwig_ui::UiBuilder, ExtensionError>;
}

/// Stable host point id for the audio editor bottom panel.
#[teilbar_ext_point(
    PACK,
    AudioEditorBottomPanel,
    id = "notwig.audio_editor_bottom_panel",
    count = 1
)]
pub struct AudioEditorBottomPanelEp;

/// Extension-drawn audio sub-editor with a validated panel frame.
#[teilbar_ext_trait]
pub trait AudioSubEditor {
    async fn descriptor(
        &self,
        cx: &Cx,
    ) -> Result<extension_audio::AudioSubEditorDescriptor, ExtensionError>;

    async fn draw(
        &self,
        cx: &Cx,
        context: extension_audio::AudioSubEditorContext,
    ) -> Result<extension_audio::AudioSubEditorFrame, ExtensionError>;
}

/// Stable host point id for audio sub-editors.
#[teilbar_ext_point(
    PACK,
    AudioSubEditor,
    id = "notwig.audio_editor.sub_editor",
    count = 0..
)]
pub struct AudioSubEditorEp;

/// Extension-drawn bottom panel with a validated panel frame.
#[teilbar_ext_trait]
pub trait BottomPanel {
    async fn descriptor(
        &self,
        cx: &Cx,
    ) -> Result<extension_bottom::BottomPanelDescriptor, ExtensionError>;

    async fn draw(
        &self,
        cx: &Cx,
        context: extension_bottom::BottomPanelContext,
    ) -> Result<extension_bottom::BottomPanelFrame, ExtensionError>;
}

/// Stable host point id for bottom panels.
#[teilbar_ext_point(PACK, BottomPanel, id = "notwig.bottom_panel", count = 0..)]
pub struct BottomPanelEp;

/// Extension-drawn device panel keyed by device type id.
#[teilbar_ext_trait]
pub trait DevicePanel {
    async fn descriptor(&self, cx: &Cx) -> Result<String, ExtensionError>;

    async fn draw(
        &self,
        cx: &Cx,
        context: notwig_core::DeviceDrawContext,
    ) -> Result<notwig_core::PanelFrame, ExtensionError>;
}

/// Host point id for device panels.
#[teilbar_ext_point(PACK, DevicePanel, id = "notwig.device_panel", count = 0..)]
pub struct DevicePanelEp;
