# Automation Editor

Point: `AutomationEditorEp` · Implementation: `CoreAutomationEditor`

The automation editor mirrors the legacy whole-lane editor layout: a 150 px
header column, a 32 px ruler, and the value-mapped curve area. The header shows
the track and automated parameter plus the curve value at the playhead. The ruler
shows bar numbers, the loop range, the time selection, play start, and playhead;
clicking or dragging it moves the play start.

The lane background shows the parent track's clips with their names, MIDI note
lines, and clip colors. The curve uses the lane's native `value_min`/`value_max`
range, draws a center guide for bipolar lanes, and paints the current time
selection.

Point interactions: double-click empty space adds a point, clicking a point
selects it (Shift/Cmd toggles), dragging moves the selected points, Delete removes
them, and the arrow keys nudge selected points. Edits are emitted as
`SetAutomationCurve` only when a gesture changes the curve.

Reads: `ProjectDoc`, `TransportView`, `AppShellState`, `AppTimelineState`,
`AppEditorState`, `AutomationEditorState`.
Emits: `SetAutomationCurve`, `SetPlayStart`.
