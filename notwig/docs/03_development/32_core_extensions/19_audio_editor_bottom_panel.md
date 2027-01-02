# Audio Editor Bottom Panel

Key: `AudioEditorKey` (bottom-panel entry) · Implementation: `CoreAudioEditor`

The bottom region of the audio editor uses the same core audio editor
implementation with the bottom-panel sizing. It is a separate entry so a pack
can replace the bottom surface without replacing the main audio editor.

Depends on: audio editor drawing, audio waveforms, transport, timeline state.
