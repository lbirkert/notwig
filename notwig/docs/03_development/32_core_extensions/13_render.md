# Render

Point: `RenderEp` · Implementation: `CoreRender`

The render window configures mixdown export: format (WAV, AIFF, FLAC, MP3,
Ogg Vorbis), bit depth when applicable, dither, normalize, stem export, start
and end range, and the render action. Progress and completion state are shown in
the same window.

Reads: `ProjectDoc`, `AppShellState`, `AppRenderState`.
Emits: render start/cancel intents and stores the edited render options.
