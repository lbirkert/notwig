# Extension System

Status: package loading, lifecycle phases, extension points, typed interfaces,
device DSP, commands, audio sub-editors, bottom panels, the clipboard provider,
the host-global task scheduler, guest task storage and task/host-call ABI,
structural trait hashes, host-side contract validation, and the in-process
runtime/transport core are implemented. Typed commands and typed UI draws run
through the host scheduler; descriptor queries, legacy panel paths, and device
DSP still use their synchronous bridges.

This is the development reference for the extension system. Author-facing
recipes live in [`02_extensions`](../02_extensions/00_overview.md).

## 1. Vocabulary

The extension system uses a small vocabulary deliberately. In particular, an
**extension trait** and an **interface** are not the same thing.

| Term | Meaning | Examples |
| --- | --- | --- |
| Extension trait | The author-facing trait registered on a point. It defines the implementation surface. | `DeviceExtension`, `CommandExtension`, `AudioSubEditorExtension`, `BottomPanelExtension`, a custom `Echo` trait |
| Interface | An extension trait whose trait object implements the base `ExtensionTrait` contract (`dyn T: ExtensionTrait`): structural `HASH`, `ABI_VERSION`, generated `Handle`, and typed request/response payloads. | `CommandExtension`, `AudioSubEditorExtension`, `BottomPanelExtension`, `#[notwig_ext_trait]` traits |
| `ExtensionTrait` | The base trait that turns a trait object into a callable interface: `HASH`, `ABI_VERSION`, `type Handle`, `create_handle`. | Implemented for `dyn CommandExtension`, `dyn Echo`, … |
| Extension point | A typed key, `ExtensionPoint<T>`, with a stable point id and cardinality. | `EP_NOTWIG_DEVICES`, `EP_COMMANDS`, `EP_NOTWIG_BOTTOM_PANEL` |
| Implementation | The concrete type registered on a point. | `GainDevice`, `HumanizeCommandExtension`, `ExampleBottomPanel` |
| Handle | Generated proxy that turns an interface method call into a runtime request. | `CommandExtensionHandle`, `BottomPanelExtensionHandle` |
| Runtime | The host-global task owner and execution stack. | `notwig_ext::scheduler::ExtensionRuntime` |
| Transport | Routes handles to the host call interface. | `HostCallTransport`, `RuntimeRouter`, the host invoke adapter |

Rules:

- A point is typed by an extension trait object, for example
  `ExtensionPoint<dyn CommandExtension>`.
- Not every extension trait is an interface. `DeviceExtension` uses the
  dedicated real-time ABI and deliberately has no generated handle.
- Interfaces are stable ABI surfaces. `HASH` is a structural hash of the method
  signatures; declaration order does not matter. `ABI_VERSION` is the current
  [`ABI_VERSION`] compiled into the interface.
- A point records the accepted hash and ABI version. The host runtime validates
  point declarations and implementations; the guest only records them.
- Extension code never receives `ProjectDoc`, the host `egui::Context`, or host
  pointers. It receives bounded snapshots and returns validated edits, frames,
  or actions.
- The audio callback never enters generic interface RPC. Device DSP stays on the
  dedicated block-processing ABI.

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
| `notwig-ext-api` | Guest SDK, wire types, extension points, lifecycle builders, generated interface support, panel frames, ABI helpers |
| `notwig-ext-macros` | `#[notwig_ext(...)]`, `#[notwig_ext_trait]`, and `#[notwig_ext_impl]` expansion |
| `notwig-ext` | Discovery, native/WASM/browser loading, runtime core, host adapters, contribution descriptors |
| `notwig-ext-devices` | Bundled device extension pack |
| `cargo-notwig-ext` | Scaffolding and target-specific packaging |
| `notwig-ui` | Panel compositing, shared controls, core panels, clipboard call sites |
| `notwig-app` | Composition, extension manager UI, workspace clipboard provider, command dispatch |
| `notwig-core` | Shared domain types such as `Clipboard`, `DeviceSpec`, and `CommandEffect` |

`notwig-ext-api` has no host I/O, `wasmtime`, `libloading`, or application state.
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
| `EP_NOTWIG_CLIPBOARD` | `notwig.clipboard` | Single | Clipboard provider |

### 4.2 The two registration paths

There are two registration paths because devices are tied to real-time DSP while
the other points are request/response interfaces.

| Path | Call | Stores | Used by |
| --- | --- | --- | --- |
| Typed interface | `register_extension(point, instance)` | Erased implementation under a stable implementation id | Commands, audio sub-editors, bottom panels, custom interfaces |
| Device extension | `register_device_extension(instance)` | Device factory and `DeviceSpec` under the device type id | Device DSP and device panels |
| Clipboard | Host registry | `Arc<dyn ClipboardProvider>` | Core clipboard and programmatic replacement |

The guest records each implementation's `HASH` and `ABI_VERSION` in the
registration manifest. The host runtime validates declared points and typed
interfaces: point ABI versions must match the host, and each implementation hash
and ABI version must match the host point contract. The guest does not reject
these mismatches itself.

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
  Host->>Host: check interface HASH + ABI_VERSION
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

**Data interface.** Methods are async and context-free on the wire; the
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

**UI interface.** `BottomPanelExtension` and `AudioSubEditorExtension` accept a
UI-style draw. The trait method is async; the generated adapter runs the egui
frame synchronously and returns a ready task. The macro owns the guest egui
context and instance mutex:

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

## 5. Calling another extension

### 5.1 Handle call path

```mermaid
sequenceDiagram
  participant Caller as Caller (guest or host)
  participant H as Generated Handle
  participant T as RpcTransport
  participant R as Target Runtime
  participant I as Erased Implementation

  Caller->>H: method(args)
  H->>H: bitcode::serialize(Request::method)
  H->>T: invoke_task(target, HASH, ABI_VERSION, "method", payload)
  T->>R: start child task at front
  H-->>Caller: Task
  R->>I: process_task(context, method, payload)
  I->>I: generated dispatcher -> async author method
  I-->>R: encoded Response, or Pending after starting a child task
  R->>R: poll child at front, then wake parent on completion
  R-->>T: reply bytes
  T-->>H: reply bytes
  H-->>Caller: Task resolves to Result
```

The implementation object never leaves its runtime. Only stable ids, the method,
the context, and bitcode bytes cross the boundary. The legacy synchronous host
path calls `RpcTransport::invoke`, which drives `process_task` to completion with
`block_on`; that is a compatibility bridge, not the call model.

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

The legacy synchronous host path and `block_on` bridge remain temporarily for
descriptors, commands, and UI draws. They are removed once every host call site
uses the scheduler.

### 5.3 Current call integration

| Path | Status |
| --- | --- |
| Host-global `Frame` stack, call table, `process` loop | Implemented |
| Guest task table + `HostCalls` start/poll/targets | Implemented |
| Guest `notwig_task_*` exports and host call imports | Implemented |
| Commands and typed UI draws through the scheduler | Implemented |
| Descriptors and legacy panel paths through the scheduler | Pending |
| Synchronous `notwig_ext_invoke` / `block_on` bridge | Implemented; temporary |
| Package-to-package task calls | Pending |
| Async UI draw polling with last-frame fallback | Pending |
| Browser typed invoke | Pending; browser keeps the legacy path |

### 5.4 Tasks and async-only methods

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

An implementation may inject `&Cx` after `&self`. `Cx` is an owned, cloneable
handle to the current host task:

```rust
#[notwig_ext_impl(EditorActions)]
impl MyEditor {
    async fn duplicate_selection(
        &self,
        cx: &Cx,
        request: Duplicate,
    ) -> Result<EditBatch, ExtensionError> {
        let snapshot = cx
            .get_extension(EP_NOTWIG_SELECTION)
            .snapshot()
            .await?;
        Ok(snapshot.duplicate(&request))
    }
}
```

`cx.get_extension(EP_...)` resolves the single active implementation of a point;
`cx.get_extensions(EP_...)` resolves all active targets through the host. There
is no `spawn`, `yield_now`, or `cancel`.

UI extension traits also declare async `descriptor` and `draw` methods. The
current UI adapter still runs the egui frame synchronously and returns an
already-ready task, because immediate-mode drawing cannot suspend mid-frame;
authors keep writing the egui draw body on the inherent impl. Making the frame
itself await (with a last-frame fallback) is a later host/UI change.

`Task` never crosses an ABI. The future stays in its guest task table and only
handles, call ids, and encoded payloads cross boundaries:

```mermaid
flowchart TD
  Guest["Guest task"] -->|host_call_start| Call["Frame::Call"]
  Call -->|start callee| Task["Frame::Task(callee)"]
  Task -->|poll: Pending with call| Call
  Task -->|poll: Ready| Reply["store reply in call table"]
  Reply -->|pop callee| Caller["caller Frame::Task"]
  Caller -->|host_call_poll| Caller
```

Rules:

- async methods take `&self`; do not hold a `MutexGuard`, `RefMut`, or other
  borrow across `.await`;
- request and response payloads are owned bytes (bitcode), never borrowed across
  `Pending`;
- a failed call stores an error in the call table and the caller unwinds;
- no task is dropped mid-chain; a root call runs to completion;
- `RpcTransport::invoke_task` on the guest uses the host call interface;
- async methods are not allowed on the audio callback. Device DSP stays on the
  dedicated synchronous block ABI.

The guest task exports and host call imports are in place for WASM and native
packages. Typed commands and typed bottom-panel/audio-sub-editor draws run
through the scheduler; descriptor queries and legacy panel paths still use the
synchronous `notwig_ext_invoke` bridge.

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

The interface method is async. The current adapter runs `panel_frame::run_frame`
and completes the draw task in the same frame; waiting across frames with a
last-frame fallback is pending.

Host adapters:

- `BottomPanelHost` and `AudioSubEditorHost` are traits in `notwig-ext-api`.
  They exist so `notwig-ui` can draw by stable id without depending on
  `notwig-ext`, and so UI-thread-pinned guest instances can be cached.
- They are not the extension point. The point is
  `EP_NOTWIG_BOTTOM_PANEL` / `EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR`; the adapters
  are the interim host transport. Once runtime threads route typed calls, the UI
  can hold generated handles and these traits can be removed.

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

A command is an interface on `EP_COMMANDS` with a `descriptor` method and an
`execute` method over a bounded `CommandContext`. It returns a `CommandEffect`
with at most `MAX_COMMAND_EDITS` host edits or an error. The host validates and
applies the effect through the normal command/undo path. Commands cannot mutate
`ProjectDoc` directly.

### Audio sub-editors and bottom panels

Both are UI interfaces. `descriptor` returns the id/title/order metadata; `draw`
receives the bounded context and returns a validated frame. Audio sub-editor
state is keyed by `context.clip_id` inside the registered instance. Bottom
panels are selected by stable panel id and at most one is open.

### Clipboard

`EP_NOTWIG_CLIPBOARD` is a single-provider point. `ClipboardProvider` reads and
writes the structured `notwig_core::Clipboard` plus cached platform text. The
workspace installs the core provider by default. Package clipboard contributions
are not wired through discovery yet.

## 8. Package ABI and hosts

`ABI_VERSION` is `9`. The host requires an exact match in the manifest
`api_version`, index entry, and the module's `notwig_abi_version` export. There
is no negotiation. Changing an export signature, wire layout, or documented
contract requires a bump.

| Export | Phase / call | Result |
| --- | --- | --- |
| `notwig_abi_version()` | module load | must equal `9` |
| `notwig_ext_preload()` | before load | `AbiStatus`; optional point declarations |
| `notwig_ext_load()` | after preload | `AbiStatus`; main contributions |
| `notwig_ext_registrations()` | after load, once | JSON registration manifest |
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
- The engine never calls generic interface RPC. Only compiled device processors
  enter the callback.

Generated ABI exports catch unwinding panics where possible: status calls return
`AbiStatus::Error`, pointer calls return null/empty, and destroy swallows.
Builds using `panic = "abort"` still abort. Extensions must not rely on catching
panics.

## 10. Testing

- `notwig-ext-api/tests/`: point/registry semantics, typed registration and
  dispatch, lifecycle builders, panel wire and bridge.
- `notwig-ext/tests/`: native WASM ABI, target selection, bundles, commands,
  sub-editors, bottom panels, and device packages.
- `notwig-ui/tests/extension_*.rs`: panel compositing, bottom-panel registry, and
  clipboard replacement.
- `notwig-web` and `notwig-ext/src/web/`: browser parity checks.
- `notwig-ext-devices/tests/`: bundled device contracts and DSP.
- `notwig-ext-example/tests/`: end-to-end registration, command execution, and UI
  panel draws.

## 11. Current gaps

- Cross-package point-contract validation uses the declaring package's point and
  the built-in host points. A package registering against another package's
  custom point still needs the shared point map.
- Typed commands and typed UI draws now run through the scheduler. Descriptor
  queries and legacy manifest contribution paths still use the synchronous
  `notwig_ext_invoke` bridge. A cross-package task-call integration test is still
  missing.
- `BottomPanelHost`/`AudioSubEditorHost` are still the UI-thread adapters; they
  can be replaced by generated handles once the runtime transport is wired.
- `get_extensions(EP)`/`get_extension(EP)` and `CoreExtensionRegistry` still use
  host implementations/`Arc<T>`; the route-and-handle registry is not wired into
  the app.
- Many-cardinality `Cx::get_extensions` needs a transport that can resolve point
  targets; `Cx::get_extension` is the single-provider path.
- The browser host still uses the legacy command/panel path; typed invoke is not
  wired there.
- Package clipboard contributions are not discovered or installed.
- Panel IME, accessibility trees, overlay windows, host font sharing, and
  per-frame performance budgets remain open.
- Container child chains lack depth/cycle validation. Parallel/split, sidechain,
  and multi-port routing need a later DSP ABI.
- Device state blobs, device presets, and transport/tempo-aware device APIs are
  still missing.

## 12. Implementation map

`notwig-ext-api`:

- `extension_point.rs`: point keys and cardinality.
- `extension.rs`: guest runtime, registration, erased instances, invoke dispatch.
- `registry.rs`: `CoreExtensionRegistry` and `ExtensionContext`.
- `task.rs`: `Task`, `Cx`, `HostCalls`, `TaskPoll`, host-call futures, and
  the temporary `block_on` bridge.
- `rpc.rs`: `ExtensionTrait`, `ExtensionInstance<T>`, `ErasedExtensionInstance`,
  `RpcTransport`, `RemoteTarget`, and `invoke_task`.
- `runtime.rs`: `RuntimeRequest`/`RuntimeResponse` wire types.
- `lifecycle.rs`: phase builders and registration adapters.
- `registration.rs`: runtime manifest descriptors.
- `panel_frame/`: frame wire, limits, validation, egui bridge.
- `command.rs`, `audio_editor.rs`, `bottom_panel.rs`, `clipboard.rs`: point
  contracts and generated interfaces.

`notwig-ext-macros`:

- `expand/load.rs`: lifecycle and ABI generation.
- `trait_macro.rs`: interface handle/request/response/dispatcher generation,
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
- `runtime.rs`: legacy per-extension runtime threads, routing, reentrant pumping.
- `abi/`, `native.rs`: native/WASM execution.
- `web/`: browser host.
- `bottom_panel.rs`, `sub_editor.rs`, `panel.rs`, `device.rs`: host adapters.

`notwig-ui` / `notwig-app`:

- `views/panel_registry.rs`: core bottom-panel descriptors.
- `views/shell/mod.rs`: active bottom panel and dispatch.
- `views/device_editor/panel_render.rs`: texture namespace, input, compositing.
- `workspace/clipboard_provider.rs`: core clipboard provider.
- `extensions/native.rs`, `extensions/web.rs`: host composition.
