# Device Editor

Point: `DeviceEditorEp` · Implementation: `CoreDeviceEditor`

The device editor draws the selected device chain, EQ response, stock parameter
controls, and extension/plugin device bodies. It resolves a device UI through
`DevicePanelKey(type_id)` and can open the device browser. Old-layout parity
uses the fixed 240 px panel, chain controls, EQ curve, first parameter rows, and
the guest panel area.

Reads: `ProjectDoc`, `DeviceRegistry`, `AppShellState`, `AppEditorState`,
device meters.
Emits: device parameter, chain, bypass, and browser intents.
