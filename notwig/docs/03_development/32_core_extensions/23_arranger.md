# Arranger

Point: `ArrangerEp` · Implementation: `CoreArranger`

The arranger is the main timeline surface. It draws track headers and lanes,
clips, ruler, loop range, time selection, playhead and play-start marker. It
handles clip selection, group moves, trim handles, snapping, timeline
navigation, track drops, audio-file drops, and new-track drop previews. Each
track header carries its mute/solo/record controls, volume fader, level meter,
and the automation-lane menu button.

The extension owns its vertical scroll offset and live drag scratch. Persistent
selection lives in the timeline slice; document edits are emitted as intents.
Parity targets from the pre-migration app include snapped live previews, loop
edge/body dragging, time-selection markers, and playhead placement relative to
the arranger.

Reads: `ProjectDoc`, `TransportView`, `MetersView`, `AppTimelineState`.
Emits: clip, track, selection, transport, loop, and drop intents.
