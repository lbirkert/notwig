//! Named UI extension points for the Notwig shell.
//!
//! Each module owns one extension: its trait, key, and core implementation.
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

pub use app::{App, AppKey, CoreApp};
pub use app_bar::{AppBar, AppBarKey, CoreAppBar};
pub use arranger::{Arranger, ArrangerKey, CoreArranger};
pub use audio_editor::{AudioEditor, AudioEditorKey, CoreAudioEditor};
pub use automation_editor::{AutomationEditor, AutomationEditorKey, CoreAutomationEditor};
pub use command_palette::{CommandPalette, CommandPaletteKey, CoreCommandPalette};
pub use device_browser::{CoreDeviceBrowser, DeviceBrowser, DeviceBrowserKey};
pub use device_editor::{CoreDeviceEditor, DeviceEditor, DeviceEditorKey};
pub use dsp_load::{CoreDspLoad, DspLoad, DspLoadKey};
pub use extension_bottom_panel::{
    CoreExtensionBottomPanel, ExtensionBottomPanel, ExtensionBottomPanelKey,
};
pub use help::{CoreHelp, Help, HelpKey};
pub use midi_editor::{CoreMidiEditor, MidiEditor, MidiEditorKey};
pub use notifications::{CoreNotifications, Notifications, NotificationsKey};
pub use overlays::{CoreOverlays, Overlays, OverlaysKey};
pub use project_picker::{CoreProjectPicker, ProjectPicker, ProjectPickerKey};
pub use render::{CoreRender, Render, RenderKey};
pub use settings::{CoreSettings, Settings, SettingsKey};
pub use sidebar::{CoreSidebar, Sidebar, SidebarKey};
pub use status_bar::{CoreStatusBar, StatusBar, StatusBarKey};
pub use top_bar::{CoreTopBar, TopBar, TopBarKey};
pub use windows::{CoreWindows, Windows, WindowsKey};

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
