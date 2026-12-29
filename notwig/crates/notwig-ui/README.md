# notwig-ui

The direct-egui UI crate for Notwig.

It owns the pre-UiBuilder application shell (`NotwigUi`), views and extensions,
shared widgets, controls, palette, waveform drawing, and the extension-facing
curve editor. Everything renders with `egui` directly; there is no scene
builder or layout engine.

Panel frame contracts and waveform data types live in `notwig-ext-core`; this
crate re-exports them and provides the drawing side. `notwig-devices` uses the
shared components and palette without enabling the full application feature.
