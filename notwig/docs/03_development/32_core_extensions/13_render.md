# Render

Point: `RenderEp` · Implementation: `CoreRender`

The render window configures mixdown export: file format (WAV, AIFF, FLAC,
MP3, Ogg Vorbis), bit depth when applicable, dither, normalize, stem export,
start and end range, and the render action. WAV and AIFF offer 16-bit PCM,
24-bit PCM and a 32-bit mode (float for WAV, PCM for AIFF); FLAC offers the two
PCM depths, and lossy formats hide the depth selector. Progress and completion
state are shown in the same window.

Reads: `ProjectDoc`, `AppShellState`, `AppRenderState`.
Emits: render start/cancel intents and stores the edited render options.
