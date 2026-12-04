# Tracks and Mixing

## Track kinds

Notwig has five track kinds:

| Kind | Purpose | Lane |
| --- | --- | --- |
| Audio | Hosts audio clips and audio devices. | Yes |
| Instrument | Hosts MIDI clips and instruments or effects. | Yes |
| Group | Sums child tracks and applies its own device chain. | No |
| Bus FX | A bus-style track kind for device processing. | No |
| Master | The final output. Created with every project and cannot be deleted. | No |

Only audio and instrument tracks draw clip lanes. Group and bus tracks can hold
devices and can be nested.

## Creating, selecting, and moving tracks

- Click **+ Add track** below the track list to add an audio track.
- Right-click **+ Add track** to choose audio, instrument, or group.
- Right-click a track header for the same choices plus grouping and deletion.
- Click a track header to select it. Cmd-click adds a track. Shift-click selects
  a range in the visible order.
- Drag a track name to reorder it. Drop it above or below another track, or into
  a group. The white drop line shows the destination and nesting depth.
- Drag a group's triangle to collapse or expand its children.
- Press **Cmd+G** to group the selected tracks under a new group track.

The master track is pinned at the bottom of the arranger.

## Track controls

Each track header contains:

- the track name, type icon, and color marker;
- a volume fader;
- **R**, **M**, and **S** buttons;
- a vertical peak meter;
- a menu button for the track context actions.

**R** arms an audio track for recording. An armed track monitors its selected
input through its device chain and mixer. **M** mutes the track. **S** solos it.
Solo respects group ancestry and descendants, so soloing a group keeps its
children audible.

The info panel exposes the same controls and adds:

- an editable name;
- a color picker; the final swatch with a `×` clears the explicit color so the
  track inherits from its parent group, falling back to its track-kind color;
- a comment field;
- an input picker for audio tracks, including named mono and stereo inputs from
  the audio settings;
- the active-state power button;
- pan and volume with a peak hold readout;
- the track's device list.

Audio tracks record one selected mono or stereo input. The input picker lists
only named inputs configured in **Settings > Audio**; all of them use the single
audio device selected there.

The **MONITORING** section below the input picker selects how an armed audio
track is monitored:

| Mode | Signal path | Use when |
| --- | --- | --- |
| **Disabled** | Input is not monitored. | You want to record silently. |
| **Enabled** | Track device chain → mixer → groups → master. | You need to hear the full mix path. |
| **Low Latency** | Track device chain at the device's small callback buffer; groups, sends, and master are bypassed. Track volume, pan, mute, and solo still apply. | You need the shortest monitoring delay. |

The device buffering and monitoring-latency details are in
[Audio Processing §9](../03_development/02_audio_processing.md#9-monitoring-latency-and-recording-capture).

Arm tracks before enabling record mode; clips grow in place while playback runs.

Click a peak readout to reset its held value.

While a track still has its automatic name, inserting an instrument renames an
instrument track to that instrument's display name. Renaming the track yourself
stops this automatic naming, and other track kinds keep their names when you add
devices.

## Active state

The power button in the info panel toggles a track's active state. Inactive
tracks are dimmed and their devices are skipped. Use this to compare a processed
track against the rest of the mix without removing its devices.

## Grouping and nesting

Group tracks sum their children. A child can be an audio, instrument, or another
group track. Move a track into a group by dragging its header onto the group's
row or between its children.

Group ancestry affects mute and solo. It also affects latency compensation:
device latency inside a group and on the group itself is compensated before the
final mix.

## Mixing limits

Notwig mixes through track headers and the info panel. There is no dedicated
mixer view.

The engine supports internal track-to-track routing, but routing controls are
not exposed in the UI. Sends, return tracks, and sidechains are not available.
Mix with volume, pan, mute, solo, and the device chain.

## Automation

Automation is whole-lane, track-mode automation. Each lane targets one track
mixer parameter or device parameter and stores a time/value curve.

- Right-click a device parameter and choose **Show automation**, or use a
  device-card menu and choose **Automate parameter**.
- Right-click a track header and choose **Automate track parameter** for
  Volume, Pan, Mute, or Solo.
- The first lane starts at the current time selection, or with a four-bar range
  at the play start when there is no selection. Its curve starts at the current
  parameter value.

The **...** button in a track header shows or hides active automation lanes.
Double-click a lane row to open the automation editor. The editor uses the
shared curve editor and paints the track's MIDI notes and audio waveforms
behind the curve for timing reference.

- Click the line to add a point and drag it.
- Drag points or selected point groups.
- Drag a segment to bend it; Command/Ctrl-drag moves it vertically.
- Hold Shift to disable snapping.
- The editor commits one undoable curve edit when a gesture ends.

Pan and other ranges crossing zero use a bipolar display centered on zero;
other parameters use a unipolar display. Playback evaluates automation at audio
block boundaries and applies it to the target track or device parameter. Manual
values remain the fallback when a lane is empty. Write/touch/latch modes and
automation clips are not implemented.

## Audio format

The engine and asset pipeline are stereo. Mono files and mono recordings are
converted into the stereo path, while stereo inputs are recorded as stereo. More
than two channels is not a supported track format yet.

Next: [Arranger](04_arranger.md).
