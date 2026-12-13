# Audio Editor

Point: `AudioEditorEp` · Implementation: `CoreAudioEditor`

The audio clip editor draws waveform lanes, slice/region selections, the ruler,
playhead, horizontal navigation, and trim/slice gestures. It uses the shared
waveform cache and resolves extension sub-editors through
`AudioSubEditorKey`.

The editor surface keeps its local navigation and drag state; clip edits are
emitted as intents. Its bottom region is exposed separately through
`AudioEditorBottomPanelEp`.

Reads: `ProjectDoc`, `TransportView`, `WaveformCache`, `AppEditorState`.
Emits: clip range, slice, selection, and transport intents.
