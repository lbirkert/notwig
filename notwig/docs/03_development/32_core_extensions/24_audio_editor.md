# Audio Editor

Key: `AudioEditorKey` · Implementation: `CoreAudioEditor`

The audio clip editor follows the legacy layout: a 120 px header column, a 38 px
ruler, and the waveform/slice lanes below. The header selects the active surface
(`Audio Events`, `Gain`, or an extension sub-editor). The ruler draws bar numbers,
the loop range, the bar/time selection, play start, and the playhead; clicking or
dragging it moves the play start.

The lane renders the waveform from the shared `WaveformCache`, audio slices,
selection and trim handles, and the active surface. `Audio Events` edits slices
(copy/cut/paste/duplicate/delete, move and trim). `Gain` edits the clip gain
curve. Extension surfaces are resolved through `AudioSubEditorKey`.

The editor surface keeps its local navigation and drag state; clip edits are
emitted as intents. Its bottom region is exposed separately through
`AudioEditorKey` (bottom-panel entry).

Reads: `ProjectDoc`, `TransportView`, `WaveformCache`, `AppEditorState`.
Emits: `SetPlayStart`, `SetClipRange`, `SetClipSlices`, selection and transport
intents.
