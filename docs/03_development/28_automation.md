# Automation

Automation is stored in `ProjectDoc::automation` as whole-lane curves. There are
no automation clips yet. Selection is canonical session state, so an automation
edit and its curve selection undo together. A lane targets a track mixer parameter or a device
parameter and contains one `Curve` in the target parameter's native units.

## Model

`AutomationLane` records:

- a caller-supplied `AutomationLaneId`,
- the owning `TrackId`,
- an `AutomationTarget` (`Track` mixer parameter or `Device` parameter),
- native `value_min`/`value_max`,
- a `bipolar` presentation flag,
- the lane `Curve`.

Track targets cover Volume, Pan, Mute, and Solo. Device targets use the visible,
automatable parameters from the resolved `DeviceSpec`; this includes stock,
plugin, and extension devices registered in the UI device registry.

Pan and other ranges crossing zero are marked bipolar. The shared line editor
uses `fill_baseline` so the shaded area is drawn between the zero line and the
curve rather than from the bottom of the lane.

## Commands and persistence

Automation changes are canonical document commands:

- `CreateAutomationLane { lane }`
- `SetAutomationCurve { lane_id, curve }`
- `DeleteAutomationLane { lane_id }`

Apply validates bounds, curve values, track/device ownership, duplicate lane ids,
and duplicate targets. Deleting a track or device removes its automation lanes.
The field is `serde(default)` so older project documents load with no automation.

Automation commands do not rebuild the engine plan. They publish a control
update containing all lanes; the running engine replaces its automation set
without reloading devices.

## Playback evaluation

`CompiledPlan::automation` carries the lanes into the prepared runtime. At each
render block, `ActivePlan::apply_automation` evaluates every non-empty curve at
the block start time:

- track Volume/Pan/Mute update the runtime `PlanTrack`,
- track Solo updates the raw solo flag and recomputes effective solo for the
  group tree,
- device targets call the normal runtime `set_param` path.

Evaluation is at block boundaries, not sample-accurate. Empty lanes fall back to
the document/plan value. Read playback is implemented; write/touch/latch modes
are not.

## UI flow

The parameter registry is built from `DeviceSpec` metadata plus the four track
mixer parameters. Right-clicking a parameter or using a device-card menu emits
`CreateAutomationLane` with a default two-point curve (time selection, else four
bars at play start, at the current native value).

The track header **...** button toggles visibility of the track's active
automation lanes. A lane row is a compact read-only curve preview; double-click
opens the bottom-panel automation editor.

The automation editor edits the lane's whole curve through the shared
`widgets::line_editor`, and paints the owning track's audio waveforms and MIDI
notes behind it. The first editor viewport starts near the play start.
