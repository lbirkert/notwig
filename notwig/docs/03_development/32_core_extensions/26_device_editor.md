# Device Editor

Point: `DeviceEditorEp` · Implementation: `CoreDeviceEditor`

The device editor draws the selected track's main device chain as the old
card-based horizontal chain. Each device has a 32 px handle with a power toggle
and vertical name, an optional collapsed card body, and insertion points with a
plus button that opens the device browser at that chain index. Container devices
show a CHAIN tab and recursively render their child chains in depth colors.
Cards can be dragged between insertion points; a drop emits `MoveDevice`.

Extension devices render through `DEVICE_PANEL_LEAF_PREFIX` guest panels. Stock
Tool devices get the old L− / Swap L/R / R− switches and Volume, Gain, Pan,
Width knobs; Chain devices get Wet Gain and Mix knobs. EQ devices get the legacy
logarithmic response curve with draggable band points, Q handles, range
selection, and band type/frequency/gain/Q controls. Other instrument and plugin
bodies show their parameters with the old parameter search and scroll treatment.
Inactive devices are dimmed, plugin cards expose an "Open plugin window" button,
and the card context menu supports copy, cut, paste, activate/deactivate, and
remove. The selected track requirement and fixed 260 px panel height match the
pre-rewrite app.

Reads: `ProjectDoc`, `DeviceRegistry`, `AppShellState`, `AppTimelineState`.
Emits: `SetDeviceBypass`, `SelectDevice`, `SetParam`, `MoveDevice`,
`OpenPluginWindow`, `CopyDevices`, `CutDevices`, `PasteDevices`,
`SetDevicesActive`, `RemoveDevice`, and device browser opening through
`AppUiState::open_device_browser`.
