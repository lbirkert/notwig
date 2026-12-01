# notwig-ext-api

Author-facing SDK and shared boundary types for Notwig extensions.

## Purpose

`notwig-ext-api` defines the stable extension contract: devices, typed
interfaces, points, lifecycle phases, commands, audio sub-editors, bottom
panels, the clipboard provider, guest panel transport, note events, manifests,
target matching, ABI constants, and the helpers generated into extension
modules. The host uses the same wire types to validate and composite panels.

## Owns

- Guest panel frames (`PanelFrame`, `PanelInput`, meshes, texture deltas) and
  their limits/validation.
- the `#[notwig_ext(preload/load/unload)]` ABI generator, the
  `#[notwig_ext_trait]` typed-interface generator, and the
  `#[notwig_ext_impl]` typed-dispatch generator, re-exported from
  `notwig-ext-macros`;
- `PreloadBuilder`, `ExtensionBuilder`, and `UnloadContext` for the three
  extension lifecycle phases;
- `ExtensionPoint<T>` typed extension-point keys, `Cardinality`, and preload
  declaration storage; built-in point constants use the `EP_*` naming
  convention;
- runtime registration descriptors and the bounded post-load registration
  manifest;
- the fixed `notwig.core` / `Notwig Core` ownership id for built-in, in-code
  extensions;
- `DeviceExtension` and `Extension` for registering device implementations and
  delivering note events before each processed block;
- `ExtensionTrait` handles, `ExtensionInstance<T>` implementation dispatch,
  `#[notwig_ext_trait]`/`#[notwig_ext_impl]` generation, and bitcode RPC;
- guest task storage (`Task`, `TaskPoll`), the `Cx`/`HostCalls` host-call
  interface, and `RpcTransport::invoke_task`;
- host-owned UI builder tokens, operations, context, and surface contract
  (`UiHandle`, `UiOp`, `UiLayout`, `UiPadding`, `UiContext`, `UiSurfaceExtension`,
  `UiSurfaceDescriptor`, `EP_NOTWIG_UI_SURFACE`).
- `CoreExtensionRegistry` for host/core points;
- `CommandExtension`, `AudioSubEditorExtension`, `BottomPanelExtension`,
  `ClipboardProvider`, and their point contracts;
- note events (`NoteEvent`, `NoteKind`) and their fixed-size ABI wire format;
- extension manifest types, ordered entrypoints, target matching, and ABI
  constants;
- reusable ABI helpers: a stable bump heap, handle-keyed `DeviceStore` with
  per-instance locks, and checked WASM-offset/native-pointer wrappers. The
  WASM-offset helpers validate null/length, size, and alignment but require a
  guest-managed offset. The native `*_ptr` helpers are `unsafe fn` with explicit
  `# Safety` contracts; callers must guarantee pointer validity and alignment.

There are two extension UI paths:

- **Guest-egui panels.** The existing device panels, audio sub-editors, and
  bottom panels run a private `egui::Context`; the host receives validated,
  tessellated meshes and texture deltas. These panels should use the shared
  components from `notwig-ui`.
- **Host-owned UI surfaces.** `UiSurfaceExtension` receives a bounded
  `UiContext` and a `UiHandle` token, then emits `UiOp` operations. The host
  owns validation, layout, painting, and composition; the portable operation
  log is render-neutral and does not contain egui paint data. A guest-egui leaf
  remains available for complex custom painting.

The host-owned surface contract is scaffolded but package registration, host
`ui_op` imports, and renderer wiring are not complete yet, so it is not listed
as an authoring recipe. See
[`Host-Owned UI Surfaces`](../../../docs/03_development/31_host_owned_ui.md)
for the pipeline and current gaps.

This crate has no `wasmtime` and no I/O. Keep wire-format changes versioned
through `notwig_ext_api::ABI_VERSION` (currently `10`). Extensions register typed `AudioSubEditorExtension` and `BottomPanelExtension` interfaces for custom audio-editor sub-editors and editor bottom panels; implementations own their egui context and state.

Every typed-interface method is async. The trait macro lowers methods to
object-safe `Task`-returning methods and the impl macro wraps the author body in
`Task::new`. Each interface has a structural `HASH` over its method signatures
and the current `ABI_VERSION`; because `dyn`-compatible traits cannot carry
associated constants, the contract is read as
`<dyn Trait as ExtensionTrait>::HASH`. Implementations can inject `&Cx` after
`&self`:

```rust
#[notwig_ext_impl(MyExtension)]
impl MyExtension {
    async fn descriptor(&self) -> Result<MyDescriptor, ExtensionError> { /* ... */ }

    async fn refresh(&self, cx: &Cx) -> Result<MyState, ExtensionError> {
        let other = cx.get_extension(EP_OTHER);
        other.refresh().await
    }
}
```

The host owns the execution stack; the guest keeps only task futures and asks the
host to start or poll calls. Real-time DSP does not use a typed interface and
stays synchronous on `DeviceExtension`.

Device authors implement `DeviceExtension` for their device type and register it
from the load phase:

```rust
use notwig_ext_api::{EP_NOTWIG_DEVICES, DeviceExtension, ExtensionBuilder, notwig_ext};

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension.register_device_extension(MyDevice::new());
}
```

The macro generates the WASM ABI when compiling for
`wasm32-unknown-unknown` and a native shared-library ABI on desktop targets.
Cargo requires the proc macro to live in a separate crate, so
`notwig-ext-macros` is an implementation detail re-exported here; authors only
depend on `notwig-ext-api`.

Panels are dynamic: the host calls `DeviceExtension::draw` once per frame
with the guest egui `Ui` and the latest engine-measured device peaks. Queue
parameter changes through the panel helpers so the host can validate them:

```rust
use notwig_core::dsp::{DeviceSpec, DeviceUiSpec, ParamSpec, Unit};
use notwig_ext_api::{DeviceExtension, DeviceMeterSnapshot, egui, panel_frame};
use notwig_ui::{knob, section};

impl DeviceExtension for MyDevice {
    fn new() -> Self {
        Self { gain: 0.5 }
    }

    fn spec() -> DeviceSpec {
        gain_spec()
    }

    fn draw(&mut self, ui: &mut egui::Ui, _meter: DeviceMeterSnapshot) {
        section(ui, "Gain");

        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(78.0, 58.0), egui::Sense::hover());
        if let Some(norm) = knob(
            ui,
            ui.make_persistent_id("gain"),
            rect,
            self.gain,
            0.5,
            false,
            "Gain",
        ) {
            self.gain = norm;
            panel_frame::set_param_normalized(ui, gain_id(), norm);
        }
    }

    fn process(&mut self, _samples: &mut [f32]) {}
}
```

Interaction uses normal egui widgets and the shared `notwig-ui` controls. The
extension runtime owns the guest `egui::Context`, so the device only keeps its
own parameter values and view state.

Parameter and UI changes are emitted as `PanelAction` values
(`SetParamNormalized`, `SetParamValue`, `SetCursor`, `RequestRepaint`) and
returned inside `PanelFrame::actions`. The host validates them against the device
spec before applying them: parameters must exist, values must be finite, and
normalized values are clamped.

The `abi` module provides the boilerplate every extension needs:

- `abi::heap` (`alloc`, `free`, `packed_pointer`) for stable host inputs and
  extension-owned outputs;
- `abi::store::DeviceStore<T>` for handle-keyed device instances with a const
  constructor suitable for `static` use;
- `abi::pointers` (`read_param_id`, `with_str`, `with_bytes`,
  `with_audio_frames`, and the native `*_ptr` variants) for checked reads from
  extension linear memory or host pointers. WASM-offset helpers require a
  guest-managed offset; native pointer helpers are `unsafe` and document their
  `# Safety` preconditions.

### `abi` module map

| Module | Responsibility |
| --- | --- |
| `abi/heap.rs` | Fixed 1 MiB bump heap and packed pointer/length results |
| `abi/store.rs` | Handle-keyed `DeviceStore` with per-instance locks |
| `abi/pointers.rs` | Guest-offset and native raw-pointer read helpers |
| `abi.rs` | Facade, ABI version, status codes, and packed pointer helpers |

For `wasm32-unknown-unknown` extensions, depend on `notwig-core` and
`notwig-ui` with `default-features = false`. This keeps UUID `v4` and the app
shell out of the wasm module. Native builds use the same crate and do not need a
special feature. See `notwig-ext-devices` for working examples, and
[`docs/02_extensions/`](../../../docs/02_extensions/) for the package, build,
and install workflow.
