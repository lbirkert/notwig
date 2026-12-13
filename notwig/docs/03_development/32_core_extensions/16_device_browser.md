# Device Browser

Point: `DeviceBrowserEp` · Implementation: `CoreDeviceBrowser`

Modal browser for adding devices to a chain. It lists installed plugins and
stock devices from the project runtime, supports search and selection, and
inserts the chosen device at the current chain position. The regular sidebar
uses the same device catalog.

Reads: `ProjectDoc`, `ProjectRuntimeView.plugins`, `AppShellState`,
`AppEditorState`.
Emits: device insertion and browser close intents.
