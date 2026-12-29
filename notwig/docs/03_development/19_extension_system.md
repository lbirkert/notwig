# Extension System

> **Current runtime model:** Teilbar uses direct synchronous in-process
> extension calls. WASM/native dynamic loading, RPC transports, async tasks and
> the `teilbar-ui` crate were removed. `cx.extension(Point)` returns a borrowed
> reference guard that dereferences to the trait implementation, registration
> takes `Arc` factories, and shared state lives in the host `StateStore`.
> See [`Direct in-process calls`](../../../teilbar/docs/in-process.md) for the
> cross-process/WASM/mutable-reference trade-off. The task-runtime and package
> loading sections below describe the removed model and are kept only as
> historical context.

Status: package loading, lifecycle phases, extension points, typed extension traits,
device DSP, commands, audio sub-editors, bottom panels, the clipboard provider,
the host-global task scheduler, guest task storage and task/host-call ABI,
structural trait hashes, host-side contract validation, and the in-process
runtime/transport core are implemented. Typed commands, descriptors, and typed
UI draws run through the host scheduler at ABI `10`; device DSP stays on the
synchronous device ABI. Legacy guest `notwig_ext_invoke` exports remain for older
packages, but the host no longer uses them. The guest-owned `UiBuilder`, no-paint
layout core, `AppExtension` contract, `update_assets` ABI, and host painter are
implemented. The application shell is still migrating to the app contract, and
input/hit testing is not wired.

This is the development reference for the extension system. Author-facing
recipes live in [`02_extensions`](../02_extensions/00_overview.md).

## 1. Vocabulary

The extension system uses a small vocabulary deliberately. In particular, an
**extension trait** and **`ExtensionTrait`** are not the same thing.

| Term | Meaning | Examples |
| --- | --- | --- |
| Extension trait | The author-facing trait registered on a point. It defines the implementation surface. | `DeviceExtension`, `CommandExtension`, `AudioSubEditorExtension`, `BottomPanelExtension`, `AppExtension`, a custom `Echo` trait |
| `ExtensionTrait` | The base trait implemented for a callable extension trait object (`dyn T: ExtensionTrait`): structural `HASH`, `ABI_VERSION`, generated `Handle`, and typed request/response payloads via `create_handle`. | Implemented for `dyn CommandExtension`, `dyn AudioSubEditorExtension`, `dyn BottomPanelExtension`, `dyn AppExtension`, `dyn Echo`, … |
| Extension point | A typed key, `ExtensionPoint<T>`, with a stable point id and cardinality. | `EP_NOTWIG_DEVICES`, `EP_COMMANDS`, `EP_NOTWIG_BOTTOM_PANEL` |
| Implementation | The concrete type registered on a point. | `GainDevice`, `HumanizeCommandExtension`, `ExampleBottomPanel` |
| Handle | Generated proxy that turns an `ExtensionTrait` method call into a runtime request. | `CommandExtensionHandle`, `BottomPanelExtensionHandle` |
| Runtime | The host-global task owner and execution stack. | `notwig_ext::scheduler::ExtensionRuntime` |
| Transport | Routes handles to the host call boundary. | `HostCallTransport`, host-call imports, the host invoke adapter |

Rules:

- A point is typed by an extension trait object, for example
  `ExtensionPoint<dyn CommandExtension>`.
- Not every extension trait implements `ExtensionTrait`. `DeviceExtension` uses
  the dedicated real-time ABI and deliberately has no generated handle.
- `ExtensionTrait` contracts are stable ABI surfaces. `HASH` is a structural
  hash of the method signatures; declaration order does not matter.
  `ABI_VERSION` is the current [`ABI_VERSION`] compiled into the trait.
- A point records the accepted hash and ABI version. The host runtime validates
  point declarations and implementations; the guest only records them.
- Extension code never receives `ProjectDoc`, the host `egui::Context`, or host
  pointers. It receives bounded snapshots and returns validated edits, frames,
  or actions.
- The audio callback never enters generic `ExtensionTrait` RPC. Device DSP stays
  on the dedicated block-processing ABI.

## 2. What an extension ships

A package is a directory containing:

- `extension.json`: identity, version, capabilities, ordered entrypoints, and
  optional manifest-declared contributions;
- one WASM module or native shared library per target;
- optional assets and icons.

The manifest is parsed without running extension code. Entrypoints are tried in
declared order until a target loads and describes every device it declares.
Unsafe paths, duplicate ids, unsupported ABI versions, and oversized
entrypoints are rejected. Built-in extensions (devices bundled with the app,
stock UI panels) use the same points but are owned by the fixed
`notwig.core` / `Notwig Core` owner and cannot be uninstalled.

## 3. Crate map

| Crate | Owns |
| --- | --- |
| `notwig-ext-api` | Extension SDK: native traits, extension points, typed-interface runtime (`ExtensionTrait`, `Task`, `CoreExtensionRegistry`), `AppExtension`, builder re-exports, note events, panel wire types, lifecycle builders, ABI helpers, manifests, host adapters, and extension-facing line/curve/timeline widgets |
| `notwig-ext-core` | Built-in core extension: application shell, arranger, editors, panels, runtime projections, intents, commands UI, and widgets |
| `notwig-ext-macros` | `#[notwig_ext(...)]`, `#[notwig_ext_trait]`, and `#[notwig_ext_impl]` expansion |
| `notwig-ext` | Discovery, native/WASM/browser loading, runtime core, host adapters, contribution descriptors |
| `notwig-ext-devices` | Bundled device extension pack |
| `cargo-notwig-ext` | Scaffolding and target-specific packaging |
| `notwig-app::ui_renderer` | Host egui paint adapter over the layout core |
| `notwig-ui` | Pure egui drawing toolkit, `UiBuilder` with frame input/actions, and no-paint layout core |
| `notwig-app` | Composition, extension manager UI, workspace clipboard provider, command dispatch |
| `notwig-core` | Shared domain types such as `Clipboard`, `DeviceSpec`, and `CommandEffect` |

`notwig-ext-api` has no host I/O, `wasmtime`, `libloading`, or application state.
It owns the extension SDK and the extension-facing shared widgets.
`notwig-ext-core` is the built-in core extension implementation and depends on
`notwig-ext-api`; it has no host loading or packaging.
`notwig-ext` loads and executes extensions but does not own project policy.

## 4. Registration model

### 4.1 Points and contracts

`ExtensionPoint<T>` is only a typed key. It stores:

- a stable point id;
- a `Cardinality` (`Many` or `Single`);
- an optional accepted `HASH` and `ABI_VERSION` for typed points.

Typed points are created with `ExtensionPoint::typed`, `typed_many`, or
`typed_single`. They record `T::HASH` and `T::ABI_VERSION`. A root engine that
accepts a different compiled contract can use `with_trait_hash`. Untyped points
keep `None`.

Rust does not permit associated constants on a `dyn`-compatible trait, so the
contract is exposed as `<dyn Trait as ExtensionTrait>::HASH` / `ABI_VERSION` and
on the generated handle. The author trait itself stays object-safe.

The built-in points are:

| Constant | Point id | Cardinality | Contract |
| --- | --- | --- | --- |
| `EP_NOTWIG_DEVICES` | `notwig.devices` | Many | Device specs, DSP, device panels |
| `EP_COMMANDS` | `notwig.commands` | Many | Command descriptor and execute |
| `EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR` | `notwig.audio_editor.sub_editor` | Many | Audio-editor sub-editor descriptor and draw |
| `EP_NOTWIG_BOTTOM_PANEL` | `notwig.bottom_panel` | Many, one open | Bottom-panel descriptor and draw |
| `EP_NOTWIG_APP` | `notwig.app` | Single | Root app shell draw over an owned `UiBuilder` |
| `EP_NOTWIG_SIDEBAR` | `notwig.sidebar` | Single | Sidebar region draw over an owned `UiBuilder` |
| `EP_NOTWIG_ARRANGER` | `notwig.arranger` | Single | Arranger region draw over an owned `UiBuilder` |
| `EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL` | `notwig.audio_editor_bottom_panel` | Single | Audio-editor bottom-panel draw over an owned `UiBuilder` |
| `EP_NOTWIG_CLIPBOARD` | `notwig.clipboard` | Single | Clipboard provider |

`notwig-ext-core::AppExtension` composes the region points in order and is
the built-in implementation of `EP_NOTWIG_APP`. `notwig-app::UiHost` creates the
frame input, invokes the root extension, paints the returned scene, and drains
the frame actions.

### 4.2 The two registration paths

There are two registration paths because devices are tied to real-time DSP while
the other points are request/response extension traits.

| Path | Call | Stores | Used by |
| --- | --- | --- | --- |
| Typed extension trait | `register_extension(point, instance)` | Erased implementation under a stable implementation id | Commands, audio sub-editors, bottom panels, app shell, custom extension traits |
| Device extension | `register_device_extension(instance)` | Device factory and `DeviceSpec` under the device type id | Device DSP and device panels |
| Clipboard | Host registry | `Arc<dyn ClipboardProvider>` | Core clipboard and programmatic replacement |

The guest records each implementation's `HASH` and `ABI_VERSION` in the
registration manifest. The host runtime validates declared points and typed
extension traits: point ABI versions must match the host, and each
implementation hash and ABI version must match the host point contract. The
guest does not reject these mismatches itself.

Implementation ids are `module_path!()` plus the concrete type name. They are
stable for routing within one loaded extension and are recorded in the runtime
manifest.

### 4.3 Lifecycle

```mermaid
flowchart LR
  A[Scan package directories] --> B[Parse and validate manifests]
  B --> C[Preload each runnable entrypoint]
  C --> D[Load each runnable entrypoint]
  D --> E[Read runtime registration manifest]
  E --> F[Resolve manifest fallback contributions]
  F --> G[Check trait ids and build routes]
  G --> H[Query typed descriptors]
  H --> I[Publish devices, commands, panels, sub-editors]
  I --> J[On unload/drop: unload and destroy]
```

Phases are explicit in the extension crate:

```rust
#[notwig_ext(preload)]
pub fn preload(extension: &mut PreloadBuilder) {
    extension.register_extension_point(MY_POINT);
}

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension.register_device_extension(MyDevice::new());
    extension
        .register_extension(EP_COMMANDS, MyCommand)
        .expect("matching command trait");
}

#[notwig_ext(unload)]
pub fn unload(_context: &mut UnloadContext) {
    // Release extension-owned resources; the host owns teardown.
}
```

`load` is required. `preload` is required when the package declares points.
`unload` is optional. The crate root is wiring only; implementations live in
modules and `load`, `unload`, and reload hooks are last.

### 4.4 Registration schema

```mermaid
sequenceDiagram
  participant Guest as Extension load phase
  participant Point as ExtensionPoint
  participant Ext as Guest Extension runtime
  participant Host as Host resolver

  Guest->>Point: register_extension_point(point)
  Point-->>Ext: record point id + HASH + ABI_VERSION
  Guest->>Ext: register_extension(point, instance)
  Ext-->>Host: registrations() points[] + typed_interfaces[]
  Host->>Host: check point ABI_VERSION
  Host->>Host: check ExtensionTrait HASH + ABI_VERSION
  Host->>Host: build implementation_id -> target route
```

The runtime registration manifest is JSON. Important descriptors:

| Descriptor | Fields |
| --- | --- |
| `ExtensionPointDescriptor` | `id`, optional `hash` + `abi_version` |
| `DeviceRegistrationDescriptor` | `point`, `type_id` |
| `TypedInterfaceDescriptor` | `point`, `implementation_id`, `hash`, `abi_version` |
| Legacy command/panel descriptors | Compatibility fallback from manifest `contributes` |

New typed commands, sub-editors, and panels appear in `typed_interfaces`; their
point metadata is queried with the typed `descriptor` method. Devices appear in
`devices` and are described with the dedicated device ABI.

### 4.5 Implementation forms

`#[notwig_ext_impl(Trait)]` has two forms.

**Data extension trait.** Methods are async and context-free on the wire; the
implementation may inject `&Cx` after `&self`:

```rust
#[notwig_ext_impl(CommandExtension)]
impl MyCommand {
    async fn descriptor(&self) -> Result<CommandDescriptor, ExtensionError> { ... }

    async fn execute(
        &self,
        context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError> { ... }
}
```

**Guest-egui UI extension trait.** `BottomPanelExtension` and
`AudioSubEditorExtension` accept a UI-style draw. The trait method is async; the
generated adapter runs the egui frame synchronously and returns a ready task.
The macro owns the guest egui context and instance mutex:

```rust
#[notwig_ext_impl(BottomPanelExtension)]
impl NotesPanel {
    fn descriptor(&self) -> BottomPanelDescriptor { ... }

    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        context: &BottomPanelContext,
    ) -> BottomPanelResponse { ... }
}
```

No author code manages `egui::Context`, frame tessellation, or frame validation.

**App and UI builder trait.** `AppExtension` is the root UI contract. Its
`draw` receives an owned `UiBuilder`, may inject `&Cx`, and returns the updated
builder. The shell calls other extensions' named draw methods with
`ui.child()` and merges the result with `ui.add(child)`. Child layout is
guest-owned; the host paints the returned placed tree. The app shell migration
is still in progress.

## 5. Calling another extension

### 5.1 Handle call path

```mermaid
sequenceDiagram
  participant Caller as Caller task (Guest A)
  participant Handle as Generated Handle
  participant Calls as Host call table
  participant Sched as Host scheduler
  participant Callee as Callee task (Guest B)

  Caller->>Handle: method(args)
  Handle->>Handle: bitcode::serialize(Request)
  Handle->>Calls: enqueue call(target, HASH, ABI_VERSION, method, payload)
  Caller-->>Sched: Pending (caller suspended)
  Note over Sched: Frame::Task(A) stays on the stack while B runs
  Sched->>Calls: drain pending calls
  Sched->>Sched: push Frame::Call(B)
  Sched->>Callee: start and poll task B
  Note over Sched,Callee: B can enqueue its own call and suspend, growing the frame stack
  Callee-->>Sched: Ready(reply)
  Sched->>Calls: store reply, pop B
  Sched->>Caller: resume caller task
  Caller->>Calls: call_poll(call)
  Calls-->>Caller: Ready(reply)
  Caller-->>Sched: Ready(result)
```

The generated handle never invokes the callee runtime directly. It enqueues a
host call and the caller task yields `Pending`; the host scheduler pushes a call
frame, starts and polls the callee task, then resumes the caller with the stored
reply. Nested calls push further frames, so an in-flight call stays suspended
for exactly as long as its callee chain runs.

The implementation object never leaves its runtime. Only target ids, the method,
ABI metadata, and bitcode payloads cross the boundary. The legacy guest
`notwig_ext_invoke` export and `block_on` bridge remain for older packages, but
the host uses the task path.

### 5.2 Host-global execution stack

The host owns one `ExtensionRuntime` shared by all extensions. It keeps a single
execution stack of frames:

```rust
enum Frame {
    Task(TaskId), // a suspended or running guest task
    Call(CallId), // a call waiting to start its callee
}
```

A guest task returns `Pending` only after enqueuing exactly one call. The host
loop processes the top frame:

- `Frame::Call` starts the callee guest task and replaces the call frame with a
  callee task frame, or stores the reply immediately if the callee completes
  synchronously.
- `Frame::Task` polls the guest task. On completion it pops the frame and stores
  the reply in the call table; the caller is now the top frame and is re-polled.
- Calls are strict LIFO and the host runs the chain to completion. There is no
  `spawn`, `yield_now`, cancellation, timers, host I/O, parallel calls, or poll
  budget.
- A `Pending` task without an enqueued call is an invariant violation.

The host uses the task path for descriptors, commands, and typed UI draws on
both native and browser targets. Legacy `notwig_ext_invoke` guest exports and the
guest-side `block_on` bridge remain for older packages and author compatibility,
not as the host call model.

### 5.3 Current call integration

| Path | Status |
| --- | --- |
| Host-global `Frame` stack, call table, `process` loop | Implemented |
| Guest task table + `HostCalls` start/poll/targets | Implemented |
| Guest `notwig_task_*` exports and host call imports | Implemented |
| Typed commands, descriptors, and UI draws through the scheduler | Implemented |
| Cross-package WASM task ABI test (WAT guests) | Implemented |
| Rust-authored cross-package integration test | Pending |
| Legacy `notwig_ext_invoke` guest exports | Retained; host unused |
| Browser typed task invoke | Implemented through the same scheduler and host-call imports |

### 5.4 Async-only extension traits

Every `#[notwig_ext_trait]` method is asynchronous. Both macros reject
synchronous methods. `#[notwig_ext_trait]` lowers each `async fn` to an
object-safe `fn -> Task<Result<T, ExtensionError>>`, and `#[notwig_ext_impl]`
wraps the author body in a task. Real-time DSP does not use an extension trait;
it stays on the synchronous `DeviceExtension` block ABI.

```rust
#[notwig_ext_trait]
pub trait EditorActions {
    async fn descriptor(&self) -> Result<Descriptor, ExtensionError>;

    async fn duplicate_selection(
        &self,
        request: Duplicate,
    ) -> Result<EditBatch, ExtensionError>;
}
```

An implementation may inject `&Cx` after `&self`:

```rust
#[notwig_ext_impl(EditorActions)]
impl MyEditor {
    async fn duplicate_selection(
        &self,
        cx: &Cx,
        request: Duplicate,
    ) -> Result<EditBatch, ExtensionError> {
        let snapshot = cx
            .extension(EP_NOTWIG_SELECTION)
            .snapshot()
            .await?;
        Ok(snapshot.duplicate(&request))
    }
}
```

`cx.extension(EP_...)` resolves the single active implementation of a point;
`cx.extensions(EP_...)` resolves all active targets through the host. There
is no `spawn`, `yield_now`, or `cancel`. UI traits also declare async
`descriptor`/`draw`; the current egui adapter runs the frame synchronously and
returns a ready task.

See [`Task Runtime and Polling ABI`](30_task_runtime.md) for the frame stack,
call table, scheduler loop, guest task exports, host call imports, wire types,
and a full cross-package sequence.

## 6. UI embedding model

Extensions never receive the host `egui::Context` or host `Ui`. Each guest UI
implementation owns a private context. The generated UI adapter runs a frame,
tessellates, and returns a validated frame.

```mermaid
flowchart LR
  A["Host UI frame"] --> B["BottomPanelHost / AudioSubEditorHost"]
  B --> C["Async draw task"]
  C --> D["Guest UI object"]
  D --> E["Mutex instance and egui context"]
  E --> F["panel_frame::run_frame"]
  F --> G["PanelFrame / BottomPanelFrame / AudioSubEditorFrame"]
  G --> H["Validate and encode"]
  H --> B
  B --> I["Host composites meshes and textures"]
```

The trait method is async. The current adapter runs `panel_frame::run_frame`
and completes the draw task in the same frame; waiting across frames with a
last-frame fallback is pending.

Host adapters:

- `BottomPanelHost` and `AudioSubEditorHost` are traits in `notwig-ext-api`.
  They exist so `notwig-ext-core` views can draw by stable id without depending
  on `notwig-ext`, and so UI-thread-pinned guest instances can be cached.
- They are not the extension point. The point is
  `EP_NOTWIG_BOTTOM_PANEL` / `EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR`. The scheduler
  routes typed calls; these adapters remain for UI-thread instance caching and
  stable host ids.

Frame validation limits include 8192 meshes, 262,144 vertices, 786,432 indices,
256 textures, 8192 px per texture side, 16M texels, 256 actions, 2048 input
events, 64 KiB text, and 8 MiB serialized. Geometry must be finite, clip rects
ordered, indices in range and divisible by three, actions valid, and
`TextureId::User` rejected. Guest texture ids are remapped into a per-panel
namespace. The host keeps the last valid frame after a transient draw error.

Panels are clipped child surfaces. Floating guest windows, IME composition,
guest accessibility trees, arbitrary host widgets, host font sharing, and
overlay windows are not supported.

## 7. Contribution contracts

### Devices

A device supplies a `DeviceSpec`, a processor instance, optional note handling,
latency, and a device panel. The host and the visible panel use separate
instances. `prepare` runs before processing and on format changes; note events
arrive in block order before `process`; `destroy` runs on drop.

`DeviceSpec::container` marks a serial container whose child chain is owned by
the host. `StageThenChildren` runs the stage then children;
`ChildrenThenStage` runs children then the stage; `wet_param` selects a wet/dry
blend after children. Containers are serial only today.

### Commands

A command is a typed extension trait on `EP_COMMANDS` with a `descriptor` method
and an `execute` method over a bounded `CommandContext`. It returns a
`CommandEffect` with at most `MAX_COMMAND_EDITS` host edits or an error. The host
validates and applies the effect through the normal command/undo path. Commands
cannot mutate `ProjectDoc` directly.

### Audio sub-editors and bottom panels

Both are UI extension traits. `descriptor` returns the id/title/order metadata;
`draw` receives the bounded context and returns a validated frame. Audio
sub-editor state is keyed by `context.clip_id` inside the registered instance.
Bottom panels are selected by stable panel id and at most one is open.

### App and UI builder

`EP_NOTWIG_APP` is the root app-shell contract. The host invokes only its
`draw(ui: UiBuilder) -> Result<UiBuilder, ExtensionError>`. The shell calls other
extensions' named draw methods through generated handles, creating a child
builder with `ui.child()` and merging it with `ui.add(child)`.

`UiBuilder` is guest-owned, serializable layout state. A child can resize its
parent through its returned size, but cannot mutate the parent's existing
cursor, siblings, or layout stack. The guest measures text locally with fonts
provided by `update_assets`; the host re-shapes text when painting the returned
tree. The implementation and current gaps are documented in
[`UI Builder`](31_host_owned_ui.md).

### Clipboard

`EP_NOTWIG_CLIPBOARD` is a single-provider point. `ClipboardProvider` reads and
writes the structured `notwig_core::Clipboard` plus cached platform text. The
workspace installs the core provider by default. Package clipboard contributions
are not wired through discovery yet.

## 8. Package ABI and hosts

`ABI_VERSION` is `10`. The host requires an exact match in the manifest
`api_version`, index entry, and the module's `notwig_abi_version` export. There
is no negotiation. Changing an export signature, wire layout, or documented
contract requires a bump.

| Export | Phase / call | Result |
| --- | --- | --- |
| `notwig_abi_version()` | module load | must equal `10` |
| `notwig_ext_preload()` | before load | `AbiStatus`; optional point declarations |
| `notwig_ext_load()` | after preload | `AbiStatus`; main contributions |
| `notwig_ext_registrations()` | after load, once | JSON registration manifest |
| `notwig_ext_update_assets(bytes)` | after load / asset version change | bitcode `UiAssets`; configures guest fonts/theme |
| `notwig_ext_unload()` | instance drop | `AbiStatus`; optional cleanup |
| `notwig_alloc` / `notwig_free` | WASM calls | bump-heap pointer |
| `notwig_ext_invoke(request)` | typed descriptor/draw/execute | bitcode `RuntimeResponse` |
| `notwig_task_start(host_task, request)` | start a guest task | guest task id |
| `notwig_task_poll(task)` | poll a guest task | packed serialized `TaskPoll` |
| `notwig_task_release(task)` | release a guest task | removes it |
| `notwig_host_install(api)` | native extension load | installs host call functions |
| `notwig_device_describe(type)` | package load | serialized `DeviceSpec` |
| `notwig_device_create(type)` | engine build / panel draw | handle or failure |
| `notwig_device_prepare(handle, rate, block, channels)` | before processing | `AbiStatus` |
| `notwig_device_set_param(handle, id, tag, value)` | parameter edits | `AbiStatus` |
| `notwig_device_process(handle, audio, frames, events, count, position, playing)` | audio block | `AbiStatus` |
| `notwig_device_latency(handle)` | prepare | sample count |
| `notwig_device_draw(handle, context)` | panel frame | postcard `PanelFrame` |
| `notwig_device_destroy(handle)` | drop | removes handle |

Legacy `notwig_command_execute` and `notwig_audio_sub_editor_*` /
`notwig_bottom_panel_*` exports are still accepted from older packages but new
macros emit `notwig_ext_invoke` for those points.

WASM imports are `notwig.host.log`, `notwig.host.notify`, `call_start`,
`call_poll`, and `targets`. Native packages receive the same call functions
through `notwig_host_install`.
WASM uses a fixed 1 MiB bump heap; JSON results use packed `(ptr, len)` in a
`u64`; native uses a two-word struct. `AbiStatus` values are `Ok = 0`,
`Error = -1`, `BufferTooSmall = -2`, `UnknownDevice = -3`,
`InvalidArgument = -4`, and `FuelExhausted = -5`.

| Aspect | Native WASM (`wasmtime`) | Native library | Browser WASM |
| --- | --- | --- | --- |
| Trust | sandboxed | trusted, in-process | browser sandbox |
| Memory | 64 MiB store limit | process memory | browser-managed |
| Compute | 20M fuel per call | none | no fuel metering |
| Imports | `log`, `notify` | none; pointers | JS `log`, `notify` |
| Audio | copied through guest memory | processed in place | copied through typed arrays |
| Panels | postcard frame | postcard frame | postcard frame |

## 9. Threading and real-time rules

- Discovery, resolution, registration, and panel drawing run on the UI or host
  load thread, never in the audio callback.
- Device `process` runs on the audio path and must not allocate, block, perform
  I/O, load code, or run unbounded work. Setup belongs in `new`/`prepare`.
- `DeviceStore` keeps instances behind individual locks. Calls to one handle
  serialize; different handles do not share a lock.
- Audio and panel instances are separate; a panel never shares mutable guest
  state with its processor.
- Typed handles return tasks. The synchronous bridge must not drive a future
  that awaits a shared task runtime; that path needs the task ABI.
- Task runtimes are driven on the UI or host load thread, never from the audio
  callback.
- The engine never calls generic `ExtensionTrait` RPC. Only compiled device processors
  enter the callback.

Generated ABI exports catch unwinding panics where possible: status calls return
`AbiStatus::Error`, pointer calls return null/empty, and destroy swallows.
Builds using `panic = "abort"` still abort. Extensions must not rely on catching
panics.

## 10. Testing

- `notwig-ext-api/tests/`: point/registry semantics, typed registration and
  dispatch, lifecycle builders, panel wire and bridge, `UiBuilder` assets, and
  line/curve widgets.
- `notwig-ext-core/tests/`: the built-in core extension views, panels, editors,
  and runtime projections.
- `notwig-ext/tests/`: native WASM ABI, target selection, bundles, commands,
  sub-editors, bottom panels, and device packages.
- `notwig-ext-core/tests/extension_*.rs`: panel compositing, bottom-panel
  registry, and clipboard replacement.
- `notwig-app::web` and `notwig-ext/src/web/`: browser parity checks.
- `notwig-ext-devices/tests/`: bundled device contracts and DSP.
- `notwig-ext-example/tests/`: end-to-end registration, command execution, and UI
  panel draws.

## 11. Current gaps

- Cross-package point-contract validation uses the declaring package's point and
  the built-in host points. A package registering against another package's
  custom point still needs the shared point map.
- Typed commands, descriptors, and UI draws now run through the scheduler. A
  Rust-authored package-to-package integration test is still missing; the
  current cross-package test uses WAT guests to exercise the real ABI.
- Prebuilt extension ZIPs must be rebuilt for ABI `10`.
- Legacy `notwig_ext_invoke` guest exports remain for older packages.
- `BottomPanelHost`/`AudioSubEditorHost` are still the UI-thread adapters; they
  can be replaced by generated handles once the runtime transport is wired.
- `extensions(EP)`/`extension(EP)` and `CoreExtensionRegistry` still use
  host implementations/`Arc<T>`; the route-and-handle registry is not wired into
  the app.
- `Cx::extensions` resolves targets from the host call table; the table is
  populated from typed extension trait registrations.
- The browser host now uses the typed scheduler for descriptors, commands,
  sub-editors, and bottom panels. Legacy `notwig_command_execute`/panel exports
  remain only as a fallback for older packages.
- Package clipboard contributions are not discovered or installed.
- Panel IME, accessibility trees, overlay windows, host font sharing, and
  per-frame performance budgets remain open.
- Container child chains lack depth/cycle validation. Parallel/split, sidechain,
  and multi-port routing need a later DSP ABI.
- Device state blobs, device presets, and transport/tempo-aware device APIs are
  still missing.

## 12. Implementation map

`notwig-ext-core`:

- `views/`, `widgets/`, `runtime.rs`, `state/`, `commands/`, `intent.rs`,
  `automation.rs`, `waveform.rs`, `format.rs`: the built-in core extension views,
  panels, editors, intents, and widgets.

`notwig-ext-api`:

- `extension_point.rs`: point keys and cardinality.
- `registry.rs`: `CoreExtensionRegistry` and `ExtensionContext`.
- `task.rs`: `Task`, `Cx`, `HostCalls`, `TaskPoll`, host-call futures, and
  the temporary `block_on` bridge.
- `rpc.rs`: `ExtensionTrait`, `ExtensionInstance<T>`, `ErasedExtensionInstance`,
  `RpcTransport`, `RemoteTarget`, and `invoke_task`.
- `note.rs`: note events and the fixed-size wire format.
- `command.rs`, `audio_editor.rs`, `bottom_panel.rs`, `clipboard.rs`, `device.rs`:
  native point contracts and generated extension trait support.
- `ui_builder.rs`: the `AppExtension` contract and builder re-exports.
- `extension_ui.rs`, `line_editor.rs`, `curve_selection.rs`, `timeline_grid.rs`,
  `snap.rs`, `area.rs`: extension-facing musical-time and curve widgets.
- `extension.rs`: guest runtime, registration, erased instances, and invoke
  dispatch.
- `runtime.rs`: `RuntimeRequest`/`RuntimeResponse` wire types.
- `lifecycle.rs`: phase builders and registration adapters.
- `registration.rs`: runtime manifest descriptors.
- `panel_frame/`: frame wire, limits, validation, egui bridge.
- `abi/`, `config.rs`, `index.rs`, `manifest.rs`, `status.rs`, `target.rs`:
  packaging, ABI, and host-facing metadata.

`notwig-ext-macros`:

- `expand/load.rs`: lifecycle and ABI generation.
- `trait_macro.rs`: extension trait handle/request/response/dispatcher generation,
  including lowering `async fn` to `Task`-returning object-safe methods.
- `impl_macro.rs`: data and UI implementation dispatch generation, including
  task dispatch and `&Cx` injection.

`notwig-ext`:

- `host.rs`, `compiled.rs`, `contributions.rs`: discovery, loading, resolution,
  descriptor queries, and target maps.
- `abi/host.rs`: WASM host imports for logs, host calls, and target resolution.
- `native.rs`: native task exports and host call function table.
- `scheduler.rs`: host-global `Frame` stack, call table, and `process` loop.
- `host_runtime.rs`: connects the scheduler to stable extension instances and
  the shared guest call state.
- `call_state.rs`: host call queue/reply table shared with guest imports.
- `abi/`, `native.rs`: native/WASM execution.
- `web/`: browser host, scheduler bridge, JS host-call glue, and typed ABI.
- `bottom_panel.rs`, `sub_editor.rs`, `panel.rs`, `device.rs`: host adapters.

`notwig-ext-core` / `notwig-app`:

- `views/panel_registry.rs`: core bottom-panel descriptors.
- `views/shell/mod.rs`: active bottom panel and dispatch.
- `views/device_editor/panel_render.rs`: texture namespace, input, compositing.
- `workspace/clipboard_provider.rs`: core clipboard provider.
- `extensions/native.rs`, `extensions/web.rs`: host composition.
