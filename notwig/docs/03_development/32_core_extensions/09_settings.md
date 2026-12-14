# Settings

Point: `SettingsEp` · Implementation: `CoreSettings`

The settings window is a modal window with a category sidebar and content page.
Current categories cover audio devices and routing, extension management and
indexes, and shortcuts. The audio page configures driver, device, sample rate,
device and project block sizes, named input/output channels, and the master
output. Named channels appear in the track input picker for recording. The
extension page installs, reloads, and removes packs and manages extension index
sources. Available index entries can be installed directly, and installed
packs with a newer index version show an update action. the shortcut page edits bindings.

The window owns its scroll offset and shortcut capture state. Audio editing uses
a draft `AudioSettingsValue` so device changes are applied explicitly rather
than while the user drags.

Reads: `AudioSettingsView`, `ExtensionsView`, `ExtensionIndexView`,
`AppSettingsState`, `AppCommandState`.
Emits: audio settings, extension management, and shortcut changes.
