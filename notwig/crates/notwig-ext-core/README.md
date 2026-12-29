# notwig-ext-core

Core extension contracts for Notwig, built on Teilbar's extension API.

## Required module structure

Every module in this crate is an **extension definition** for one domain (for
example `audio_editor`, `midi_editor`, `sidebar`, `commands`). The file layout
is mandatory and must stay consistent across all modules:

1. **Extension traits first.** Declare each domain trait with
   `#[teilbar_ext_trait]` at the top of the file.
2. **Extension points second.** Declare each singleton point with
   `#[teilbar_ext_point(PACK, Trait, id = "...", count = 1)]` directly below
   its trait. Point marker structs are named `<Domain>Ep`. Open-ended families
   use `#[teilbar_ext_key(Trait)] pub struct DomainKey<'a>(&'a str);` instead;
   keys are the only way to address more than one provider of a family.
3. **Implementations may follow** the trait/point definitions.
4. **A `load` method** is placed below the definitions. It takes a
   `&mut ExtensionPack` and registers singleton modules' point **and a built-in
   implementation**: `pack.defines(XxxEp); pack.adds(XxxEp, || std::sync::Arc::new(CoreXxx));`.
   Never declare a singleton without an implementation. Use `count = 1` (never
   `0..=1`) for singleton panes. Key families are registered by `pack.adds`
   with a key, for example `pack.adds(DomainKey("id"), || std::sync::Arc::new(CoreXxx))`.
5. **`lib.rs` builds the core pack** by calling each module's `load` method in
   one `#[teilbar_ext_pack] pub fn build(pack: &mut ExtensionPack)`.

Every pane is an extension. The shell, app bar, top bar, status bar, sidebar,
arranger, each editor (audio, MIDI, device, automation), the extension bottom
panel, and every dialog/window (command palette, settings, help, notifications,
DSP load, render, project picker, recovery, device browser) has its own trait,
`<Pane>Ep` point, and `load` method. Keep this granularity; do not collapse panes
back into one coarse `App` trait.

Pure data modules (for example `snap`, `geometry`, `note`, `timeline_grid`) have
no extension surface; they keep plain contract types and helpers only.

Do not reintroduce the old `ExtensionPoint::typed_single(...)` constants or
`EP_...` names. Teilbar owns the point type and the runtime.

## Not owned here

Shared drawing helpers live in `notwig-ui` (`area`, `timeline_grid`,
`line_editor`, `extension_ui`, `components`). Domain data types live in
`notwig-core` (`snap`, `note`, `curve_selection`, `beats_to_time`). This crate
also owns panel frame contracts and waveform peak data so the UI crate can
depend on it without creating a cycle. This crate contains extension traits,
their points, registration helpers, and extension-boundary glue.

## Application state

The host owns a shared `StateStore`. Every state responsibility is its own
object declared by the Notwig pack with `pack.defines_state::<T>()` and fetched
by extensions through `cx.state::<T>()`. The objects are the document
(`ProjectDoc`), the device registry, waveform cache, the runtime slices
(`TransportView`, `MetersView`, `AudioFilesView`, `AudioSettingsView`,
`EngineView`, `DspAnalysisView`, `ProjectRuntimeView`, `RecordingTakesView`,
`Clipboard`, `ExtensionsView`, `ExtensionIconsView`, `ExtensionIndexView`), and
the UI slices (`AppShellState`, `AppTimelineState`, `AppEditorState`,
`AppCommandState`, `AppSettingsState`, `AppRenderState`, `AppProjectPickerState`,
`AppAnalyzerState`, `AppDebugState`). Panes fetch only the objects they need,
pass explicit slice references to drawing helpers, and return only the objects
they changed. Local view state such as scroll offsets belongs to the owning
extension rather than shared state.
UI is drawn directly with `egui`; `UiBuilder` has been removed. State is never
passed through thread-local, raw-pointer, `ctx.state`, or scoped frame bridges.
