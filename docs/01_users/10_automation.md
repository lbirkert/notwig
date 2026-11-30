# Automation

Automation is whole-lane, track-mode automation. Each automation lane targets one
parameter and contains a time/value curve over the arrangement timeline.

```mermaid
flowchart LR
  Target["Track mixer or<br/>device parameter"] --> Lane["Automation lane<br/>one curve"]
  Lane --> Evaluate["Evaluate at each<br/>audio block"]
  Evaluate --> Apply["Apply value to<br/>track or device"]
```

## Add automation

- Right-click a device parameter and choose **Show automation**.
- Open a device-card menu and use **Automate parameter** for any visible,
  automatable parameter.
- Right-click a track header and use **Automate track parameter** for Volume,
  Pan, Mute, or Solo.

The first automation lane starts at the current time selection, or with a
four-bar range at the play start when there is no time selection. Its curve
starts at the parameter's current value.

## Automation lanes

The **...** button in a track header shows or hides that track's active
automation lanes. A lane is active when its curve has at least one point.
Double-click an automation lane row to open the automation editor.

## Automation editor

The automation editor edits the whole lane. It uses the shared curve editor and
shows the track's MIDI notes and audio waveforms behind the curve for timing
reference.

- Click the line to add a point and drag it.
- Drag points or selected point groups.
- Drag a segment to bend it; Command/Ctrl-drag moves it vertically.
- Shift disables snapping while editing.
- The editor emits one undoable curve edit when a gesture ends.

Pan and other parameters whose range crosses zero use a bipolar display: the
zero line is in the middle and the filled area is drawn between zero and the
curve. Other parameters use a unipolar display.

## Playback

Automation is evaluated at audio block boundaries during playback and applied to
the target track mixer parameter or device parameter. Manual values remain the
fallback when a lane is empty.

Write/touch/latch automation modes and automation clips are not implemented.
