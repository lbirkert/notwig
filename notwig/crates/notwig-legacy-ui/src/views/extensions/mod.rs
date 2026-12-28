//! Named UI extension points for the Notwig shell.
//!
//! Each module owns one extension: its trait, point, and core implementation.
//! The root `App` extension composes the application exclusively through these
//! extension handles.

use teilbar_ext::{ExtensionPack, ExtensionPackConfig};

pub const UI_PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.ui",
    name: "Notwig UI",
    author: "notwig",
};

pub mod app;
pub mod app_bar;
pub mod arranger;
pub mod audio_editor;
pub mod automation_editor;
pub mod command_palette;
pub mod device_browser;
pub mod device_editor;
pub mod dsp_load;
pub mod extension_bottom_panel;
pub mod help;
pub mod midi_editor;
pub mod notifications;
pub mod overlays;
pub mod project_picker;
pub mod render;
pub mod settings;
pub mod sidebar;
pub mod status_bar;
pub mod top_bar;
pub mod windows;

pub use app::{App, AppEp, CoreApp};
pub use app_bar::{AppBar, AppBarEp, CoreAppBar};
pub use arranger::{Arranger, ArrangerEp, CoreArranger};
pub use audio_editor::{AudioEditor, AudioEditorEp, CoreAudioEditor};
pub use automation_editor::{AutomationEditor, AutomationEditorEp, CoreAutomationEditor};
pub use command_palette::{CommandPalette, CommandPaletteEp, CoreCommandPalette};
pub use device_browser::{CoreDeviceBrowser, DeviceBrowser, DeviceBrowserEp};
pub use device_editor::{CoreDeviceEditor, DeviceEditor, DeviceEditorEp};
pub use dsp_load::{CoreDspLoad, DspLoad, DspLoadEp};
pub use extension_bottom_panel::{
    CoreExtensionBottomPanel, ExtensionBottomPanel, ExtensionBottomPanelEp,
};
pub use help::{CoreHelp, Help, HelpEp};
pub use midi_editor::{CoreMidiEditor, MidiEditor, MidiEditorEp};
pub use notifications::{CoreNotifications, Notifications, NotificationsEp};
pub use overlays::{CoreOverlays, Overlays, OverlaysEp};
pub use project_picker::{CoreProjectPicker, ProjectPicker, ProjectPickerEp};
pub use render::{CoreRender, Render, RenderEp};
pub use settings::{CoreSettings, Settings, SettingsEp};
pub use sidebar::{CoreSidebar, Sidebar, SidebarEp};
pub use status_bar::{CoreStatusBar, StatusBar, StatusBarEp};
pub use top_bar::{CoreTopBar, TopBar, TopBarEp};
pub use windows::{CoreWindows, Windows, WindowsEp};

/// Registers every UI extension in the Notwig UI pack.
pub fn build_ui(pack: &mut ExtensionPack) {
    app::load(pack);
    app_bar::load(pack);
    top_bar::load(pack);
    status_bar::load(pack);
    sidebar::load(pack);
    arranger::load(pack);
    audio_editor::load(pack);
    midi_editor::load(pack);
    device_editor::load(pack);
    automation_editor::load(pack);
    extension_bottom_panel::load(pack);
    device_browser::load(pack);
    command_palette::load(pack);
    settings::load(pack);
    dsp_load::load(pack);
    render::load(pack);
    project_picker::load(pack);
    notifications::load(pack);
    help::load(pack);
    windows::load(pack);
    overlays::load(pack);
}
