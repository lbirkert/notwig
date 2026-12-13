# Status Bar

Point: `StatusBarEp` · Implementation: `CoreStatusBar`

The 40 px status bar exposes workspace visibility and editor switching:

- toggle the info sidebar;
- toggle the device editor;
- toggle the clip/MIDI editor;
- show/hide the device editor action button.

Reads: `ProjectDoc`, `AppShellState`, `AppEditorState`.
Emits: no custom intent; it mutates the UI slices it owns.
