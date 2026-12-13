# Top Bar

Point: `TopBarEp` · Implementation: `CoreTopBar`

The top bar owns transport and engine controls:

- FILE menu (new/open/save/save as/import/settings/render/quit and project
  actions);
- play/pause, stop, record, loop, and metronome;
- DSP CPU widget that opens the analysis window;
- tempo and time-signature controls;
- musical and wall-clock position readouts;
- master stereo peak meter;
- engine context menu with stop/start/restart audio engine and audio settings.

The engine panel is right-clickable and the master meter uses the same -60 dB
stereo scale as the old app.

Reads: `ProjectDoc`, `TransportView`, `EngineView`, `MetersView`,
`AppShellState`, `AppRenderState`.
Emits: transport, tempo, time-signature, engine, project, settings, and render
intents.
