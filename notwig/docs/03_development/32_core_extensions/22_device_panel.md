# Device Panel

Key: `DevicePanelKey<'a>(&'a str)` · Trait: `DevicePanel`

Open-ended extension family for device UIs, keyed by device type id. A pack
supplies a descriptor and a draw method that receives a bounded
`DeviceDrawContext` and returns a validated `PanelFrame`. The context carries
the device parameters, input/output meter snapshot, theme snapshot, and panel
input.

Stock and plugin devices use the same key family. The sidebar and device editor
resolve a panel by type id rather than by extension implementation type.
