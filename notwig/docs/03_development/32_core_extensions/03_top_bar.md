# Top Bar

Point: `TopBarEp` · Implementation: `CoreTopBar`

The top bar owns transport and engine controls:

- FILE menu matching the old app: recent projects submenu, new/open/save/save
  as, download (wasm), import audio, settings, and render mixdown;
- play/pause, stop, record, loop, and metronome;
- DSP CPU widget that opens the analysis window;
- tempo and time-signature controls;
- musical and wall-clock position readouts;
- master stereo peak meter;
- engine context menu with stop/start/restart audio engine and audio settings.

The engine panel is right-clickable and the master meter uses the same -60 dB
stereo scale as the old app. File-menu rows use the old 210px layout with
Lucide icons, separators, and a hover submenu for recent projects.

Reads: `ProjectDoc`, `TransportView`, `EngineView`, `MetersView`,
`ProjectRuntimeView`, `AppShellState`, `AppRenderState`.
Emits: transport, tempo, time-signature, engine, project, settings, and render
intents.
