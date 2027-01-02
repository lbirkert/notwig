# Core Extensions

Notwig's built-in UI is the `notwig.core` extension pack. Every pane is an
extension keyed by an extension key with a `Core*` implementation; traits are
plain Rust traits. The host only supplies the egui root, the shared
`StateStore`, intents, and host services. This section documents each core
extension and the state it owns.

The pages describe the current extension boundaries, not a second composition
system. The app shell calls extensions directly with `cx.extension(...)`;
panes never reach into another `Core*` implementation.

## Dependency overview

```mermaid
flowchart TB
  App["AppKey / CoreApp"]

  App --> AppBar["AppBarKey"]
  App --> TopBar["TopBarKey"]
  App --> StatusBar["StatusBarKey"]
  App --> Sidebar["SidebarKey"]
  App --> Arranger["ArrangerKey"]
  App --> Editors["Editor keys"]
  App --> ExtensionPanel["ExtensionBottomPanelKey"]
  App --> Palette["CommandPaletteKey"]
  App --> Windows["WindowsKey"]

  Editors --> AudioEditor["AudioEditorKey"]
  Editors --> MidiEditor["MidiEditorKey"]
  Editors --> DeviceEditor["DeviceEditorKey"]
  Editors --> AutomationEditor["AutomationEditorKey"]

  AudioEditor --> AudioBottom["AudioEditorKey (bottom panel)"]
  AudioEditor --> AudioSub["AudioSubEditorKey"]
  DeviceEditor --> DevicePanel["DevicePanelKey"]
  App --> BottomPanel["BottomPanelKey"]

  Windows --> Recovery["RecoveryKey"]
  Windows --> Browser["DeviceBrowserKey"]
  Windows --> Notifications["NotificationsKey"]
  Windows --> Help["HelpKey"]
  Windows --> DspLoad["DspLoadKey"]
  Windows --> Render["RenderKey"]
  Windows --> Settings["SettingsKey"]
  Windows --> Picker["ProjectPickerKey"]

  Palette --> Commands["CommandKey / Command catalog"]
  Commands --> Shortcuts["Shortcut dispatch"]

  AppBar --> State["Shared StateStore"]
  TopBar --> State
  StatusBar --> State
  Sidebar --> State
  Arranger --> State
  Editors --> State
  Windows --> State
  Commands --> State
```

Arrows mean "draws, resolves, or reads". The dependency direction is always
from the app shell toward the smaller contract; state is passed as explicit slice
references, never through an aggregate app-state object at the drawing
boundary.

## State ownership

The pack declares separate shared objects for the document, device registry,
waveform cache, runtime projections, clipboard, and the nine UI slices. A pane
takes only the objects it needs and stores only the ones it changed. Local view
state (scroll offsets, drag scratch, open popups) belongs to the extension that
draws it.

## Pages

- [App Shell](01_app.md)
- [App Bar](02_app_bar.md)
- [Top Bar](03_top_bar.md)
- [Status Bar](04_status_bar.md)
- [Sidebar](05_sidebar.md)
- [Commands](06_commands.md)
- [Shortcuts](07_shortcuts.md)
- [Command Palette](08_command_palette.md)
- [Settings](09_settings.md)
- [Help](10_help.md)
- [Notifications](11_notifications.md)
- [DSP Load](12_dsp_load.md)
- [Render](13_render.md)
- [Project Picker](14_project_picker.md)
- [Recovery](15_recovery.md)
- [Device Browser](16_device_browser.md)
- [Windows](17_windows.md)
- [Extension Bottom Panel](18_extension_bottom_panel.md)
- [Audio Editor Bottom Panel](19_audio_editor_bottom_panel.md)
- [Audio Sub-Editor](20_audio_sub_editor.md)
- [Bottom Panel](21_bottom_panel.md)
- [Device Panel](22_device_panel.md)
- [Arranger](23_arranger.md)
- [Audio Editor](24_audio_editor.md)
- [MIDI Editor](25_midi_editor.md)
- [Device Editor](26_device_editor.md)
- [Automation Editor](27_automation_editor.md)
