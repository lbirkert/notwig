# MIDI Editor

Point: `MidiEditorEp` · Implementation: `CoreMidiEditor`

The MIDI clip editor mirrors the legacy editor layout: a 56 px piano-key column,
a 56 px track header, a 38 px ruler, the note grid, and a 62 px velocity lane.
It draws the note grid, clip-range shading, time selection, play start, playhead,
note selection, note move/resize, audition, and velocity editing. The editor owns
live drag, marquee, velocity-drag, scroll, and preview state.

Key interactions:

- Clicking a piano key auditions the pitch from `PreviewNote` and releases it with
  `ReleasePreviewNote` when the pointer is released.
- Double-clicking empty grid space creates a note; double-clicking a note removes it.
- Dragging empty grid space starts a marquee and updates the time selection.
- Clicking or dragging the ruler sets the play start.
- Clicking and dragging notes moves or trims them with snapping.
- The velocity lane edits note velocity by dragging.

Reads: `ProjectDoc`, `TransportView`, `AppEditorState`, `AppTimelineState`.
Emits: `CreateMidiNote`, `EditMidiNotes`, `PreviewNote`, `ReleasePreviewNote`,
`SetPlayStart`, and transport intents.
