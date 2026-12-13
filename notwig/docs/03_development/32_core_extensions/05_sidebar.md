# Sidebar

Point: `SidebarEp` · Implementation: `CoreSidebar`

The left sidebar is the track and device inspector. It draws track headers,
track/device selection, volume, pan, mute/solo/record-arm state, device chains,
and the information pages for tracks, clips, devices, time selection, and
imported files.

Track pages follow the previous application layout: name, colour, comment,
audio-only input and monitoring controls, the device chain with per-device power
bypass and additive selection, chain latency, then record/solo/mute controls,
pan, held peak, and the combined fader plus stereo meter.

The extension owns its scroll offset locally; selected project state lives in
the document and timeline slices. It resolves device panels through
`DevicePanelKey` for extension-provided devices.

Reads: `ProjectDoc`, `MetersView`, `AudioSettingsView`, `DeviceRegistry`,
`AppShellState`, `AppTimelineState`, `AppEditorState`.
Emits: selection, mixer, device, and editor intents.
