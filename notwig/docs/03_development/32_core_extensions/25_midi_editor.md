# MIDI Editor

Point: `MidiEditorEp` · Implementation: `CoreMidiEditor`

The MIDI clip editor draws the note grid, ruler, playhead, note selection,
note move/resize, paint, audition, and the velocity lane. It supports horizontal
navigation and snapping and keeps live note-drag state in the extension.

Reads: `ProjectDoc`, `TransportView`, `AppEditorState`.
Emits: note edits, selection, audition, and transport intents.
