# notwig-ui

Shared direct-`egui` drawing helpers and panel contracts.

## Purpose

`notwig-ui` provides reusable direct-egui drawing helpers: the shared palette,
waveform rendering, timeline grid, filled-area mesh helper, device panel
contracts/bridge, focus drag helper, and egui controls. It depends only on
`notwig-core` and `egui`, and owns no application state or extension contracts.

## Owns

- The shared color palette.
- Waveform peak data and painting (`waveform`) plus the timeline grid.
- Filled polyline area meshes (`area`).
- Device panel frame contracts, theme/action types, and the egui panel bridge
  (`panel`).
- Coarse/fine drag accumulation (`fine_drag`).
- Reusable direct-egui controls in `components/`.

## Does not own

- Domain state, musical-time types, or curves (see `notwig-core`).
- The application shell, views, intents, or runtime projections (see
  `notwig-legacy-ui` and `notwig-ext-core`).

## Module map

| Module | Contents |
|---|---|
| `palette.rs` | Shared color constants |
| `waveform.rs` | Waveform peak cache and direct-egui painting |
| `timeline_grid.rs` | Timeline grid geometry, painting, and snap-bypass rules |
| `area.rs` | Filled polyline/curve area meshes |
| `panel/` | Panel frame contracts, actions, theme, and egui bridge |
| `fine_drag.rs` | Shared coarse/fine drag offsets |
| `components/` | Reusable egui controls and meters |
