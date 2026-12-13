# Bottom Panel

Key: `BottomPanelKey<'a>(&'a str)` · Trait: `BottomPanel`

Open-ended extension family for docked bottom panels. Each panel has a bounded
descriptor (id, title, ordering hint, owning extension) and draws a validated
`PanelFrame` from a serialized `BottomPanelContext` containing the document
revision, input snapshot, and theme.

The panel returns `CommandEffect` instead of mutating the document directly.
