# Device Editor

Point: `DeviceEditorEp` · Implementation: `CoreDeviceEditor`

The device editor draws the selected track's main device chain as the old
card-based horizontal chain. Each device has a 32 px handle with a power toggle
and vertical name, an optional collapsed card body, and insertion points with a
plus button that opens the device browser at that chain index. Container devices
show a CHAIN tab and recursively render their child chains in depth colors.
Cards can be dragged between insertion points; a drop emits `MoveDevice`.

Extension devices render through `DEVICE_PANEL_LEAF_PREFIX` guest panels. Stock,
instrument, and plugin bodies show their parameters with the old parameter
search and scroll treatment. The selected track requirement and fixed 260 px
panel height match the pre-rewrite app.

Reads: `ProjectDoc`, `DeviceRegistry`, `AppShellState`, `AppTimelineState`.
Emits: `SetDeviceBypass`, `SelectDevice`, `SetParam`, `MoveDevice`, and device
browser opening through `AppUiState::open_device_browser`.
