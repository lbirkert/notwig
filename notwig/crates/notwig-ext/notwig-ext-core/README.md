# notwig-ext-core

The built-in Notwig core extension.

## Purpose

`notwig-ext-core` implements the core extension surfaces — the application
shell, arranger, editors, panels, runtime projections, and their widgets — on top
of the extension API in `notwig-ext-api` and the drawing toolkit in
`notwig-ui`.

It is conceptually a separate extension package rather than part of the SDK.
The code lives here until it is split into dedicated `notwig-ext-*` crates.

## Owns

- The application shell and arranger, composed with `UiBuilder` regions.
- `AppUiState`, the host-owned region state container (not a draw entrypoint).
- Audio clip, MIDI, device, info, settings, render, and DSP views.
- View state, intents, command catalog/shortcuts, waveform cache, and formatting.
- Core extension widgets, icons, theme, and clipboard projection types.
- Re-exports of the extension-facing musical-time and curve widgets from
  `notwig-ext-api`.

## Does not own

- The extension API: traits, extension points, typed-interface runtime, lifecycle,
  manifests, ABI, or host adapters (see `notwig-ext-api`).
- Generic drawing controls or the no-paint layout core (see `notwig-ui`).
- Loading, packaging, or host execution (see `notwig-ext`).
- Bundled device implementations (see `notwig-ext-devices`).
