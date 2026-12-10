use teilbar_ext::ExtensionPackConfig;
use teilbar_ext::{teilbar_ext_point, teilbar_ext_trait};

/// Core owner identity. Core registrations use the same point ids as packages.
pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.core",
    name: "Notwig Core",
    author: "notwig",
};

/// Commands contributed by extensions and by the built-in catalog.
#[teilbar_ext_trait]
pub trait Command {
    async fn descriptor(
        &self,
        cx: &::teilbar_ext::Cx,
    ) -> Result<notwig_core::extension_command::CommandDescriptor, ::teilbar_ext::ExtensionError>;

    async fn execute(
        &self,
        cx: &::teilbar_ext::Cx,
        context: notwig_core::extension_command::CommandContext,
    ) -> Result<notwig_core::extension_command::CommandEffect, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for commands, preserved from the previous system.
#[teilbar_ext_point(PACK, Command, id = "notwig.commands", count = 0..)]
pub struct CommandsEp;

/// Root application shell drawn through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait App {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the application shell.
#[teilbar_ext_point(PACK, App, id = "notwig.app", count = 1)]
pub struct AppEp;

/// Sidebar region drawn through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Sidebar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the sidebar.
#[teilbar_ext_point(PACK, Sidebar, id = "notwig.sidebar", count = 1)]
pub struct SidebarEp;

/// Arranger region drawn through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Arranger {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the arranger.
#[teilbar_ext_point(PACK, Arranger, id = "notwig.arranger", count = 1)]
pub struct ArrangerEp;

/// Bottom region of the audio editor, drawn through a `UiBuilder`.
#[teilbar_ext_trait]
pub trait AudioEditorBottomPanel {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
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
        cx: &::teilbar_ext::Cx,
    ) -> Result<notwig_core::extension_audio::AudioSubEditorDescriptor, ::teilbar_ext::ExtensionError>;

    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        context: notwig_core::extension_audio::AudioSubEditorContext,
    ) -> Result<notwig_core::extension_audio::AudioSubEditorFrame, ::teilbar_ext::ExtensionError>;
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
        cx: &::teilbar_ext::Cx,
    ) -> Result<notwig_core::extension_bottom::BottomPanelDescriptor, ::teilbar_ext::ExtensionError>;

    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        context: notwig_core::extension_bottom::BottomPanelContext,
    ) -> Result<notwig_core::extension_bottom::BottomPanelFrame, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for bottom panels.
#[teilbar_ext_point(PACK, BottomPanel, id = "notwig.bottom_panel", count = 0..)]
pub struct BottomPanelEp;

/// Extension-drawn device panel keyed by device type id.
#[teilbar_ext_trait]
pub trait DevicePanel {
    async fn descriptor(
        &self,
        cx: &::teilbar_ext::Cx,
    ) -> Result<String, ::teilbar_ext::ExtensionError>;

    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        context: notwig_core::DeviceDrawContext,
    ) -> Result<notwig_core::PanelFrame, ::teilbar_ext::ExtensionError>;
}

/// Host point id for device panels.
#[teilbar_ext_point(PACK, DevicePanel, id = "notwig.device_panel", count = 0..)]
pub struct DevicePanelEp;
