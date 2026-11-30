# Polling Migration

Status: complete. The host-global scheduler, guest task storage, WASM/native
task exports and host-call imports, the host scheduler bridge, typed commands,
descriptors, and UI draws, the ABI `10` bump, and a cross-package WASM task ABI
test are implemented. Legacy `notwig_ext_invoke` guest exports remain for older
packages but the host does not use them.

## Target invariants

- One global host-owned `ExtensionRuntime`, never one per extension.
- One execution stack: `Vec<Frame>` with `Frame::{Task(TaskId), Call(CallId)}`.
- A task returns `Pending` only after enqueuing exactly one call.
- Call replies live in a host table keyed by `CallId`; the caller polls the
  reply through the host.
- All extension-trait calls are async tasks, including descriptors, commands,
  and UI draws.
- No `spawn`, `yield_now`, `cancel`, timers, host I/O, parallel calls, or
  polling budget.
- `Cx` exposes only `get_extension`/`get_extensions`.
- The host validates `HASH` and `ABI_VERSION`; guests only record them.
- The host runs a root call chain to completion.

## Architecture

```text
host ExtensionRuntime
  stack: Vec<Frame>              Frame::Task(TaskId) | Frame::Call(CallId)
  calls: BTreeMap<CallId, ...>   target, caller, reply
  tasks: BTreeMap<TaskId, ...>   extension, guest task id, caller call

guest task storage
  task table: opaque futures
  exports: notwig_task_start / poll / release
  imports: notwig_host_call_start / poll / targets
```

The host loop:

```rust
while let Some(frame) = self.stack.last().copied() {
    match frame {
        Frame::Call(call) => self.process_call(call),
        Frame::Task(task) => match self.poll_task(task) {
            TaskPoll::Pending => {}
            TaskPoll::Ready(reply) => self.finish_task(task, Ok(reply)),
            TaskPoll::Error(error) => self.finish_task(task, Err(error)),
        },
    }
}
```

Starting a call replaces the `Frame::Call` with a `Frame::Task` for the callee.
Completing the callee pops its task frame and stores the reply in the call
table. The caller is then the top frame and is re-polled; its call future reads
the reply.

## Migration phases

### Phase 1: Host-global scheduler

Add the host scheduler without wiring guest ABI yet.

Files:

- `crates/notwig-ext/notwig-ext/src/scheduler.rs` (new)
- `crates/notwig-ext/notwig-ext/src/lib.rs`
- `crates/notwig-ext/notwig-ext/tests/scheduler.rs` (new)

Deliver:

- `Frame`, `TaskId`, `CallId`, `CallState`, `HostTask`, `TaskPoll`.
- `HostExtension` bridge for start/poll/release/targets.
- `CallSink` for enqueuing calls during a poll.
- `ExtensionRuntime::start_root`, `process`, `process_call`, `poll_task`,
  `finish_task`, `take_call_reply`, `targets`.
- Invariant check: `Pending` without an enqueued call becomes an error.
- Tests: A→B→C, immediate call completion, error propagation, same-extension
  reentrancy, pending-without-call.

Commit: `feat: add host-global extension scheduler`

### Phase 2: Slim guest task storage

Files:

- `crates/notwig-ext/notwig-ext-api/src/task.rs`
- `crates/notwig-ext/notwig-ext-api/src/registry.rs`
- `crates/notwig-ext/notwig-ext-api/src/extension.rs`
- macros and tests.

Deliver:

- Keep `Task<T>` as the boxed future type.
- Remove the guest `TaskRuntime`, ready queue, wakers, `TaskTransport`,
  `TaskDispatch`, `spawn`, `yield_now`, and `cancel`.
- Keep a hidden `block_on` only for the temporary synchronous host bridge until
  Phase 4 moves all host call sites to the scheduler.
- Add a `HostCalls` interface: call start, call poll, and target resolution.
- `Cx` holds the host task id and `HostCalls`; keep only
  `get_extension`/`get_extensions`.
- Add a guest task table in `Extension`: start, poll, release.
- Keep the synchronous `process` path temporarily so the app keeps working.

Commit: `refactor: reduce guest tasks to storage and host calls`

### Phase 3: Guest ABI exports and host imports

Files:

- `crates/notwig-ext/notwig-ext-macros/src/expand/load.rs`
- `crates/notwig-ext/notwig-ext/src/instance.rs`
- `crates/notwig-ext/notwig-ext/src/abi/*`, `native.rs`, `web/instance/*`
- `crates/notwig-ext/notwig-ext/src/host.rs`

Guest exports:

```text
notwig_task_start(host_task_id, request) -> guest_task_id
notwig_task_poll(guest_task_id) -> Pending | Ready(bytes) | Error
notwig_task_release(guest_task_id)
```

Guest imports:

```text
notwig_host_call_start(caller_task, target, hash, abi, method, payload) -> call_id
notwig_host_call_poll(call_id) -> Pending | Ready(bytes) | Error
notwig_host_targets(point_id, hash, abi) -> targets
```

Rules:

- WASM uses `Linker::func_wrap` for host imports.
- Native uses a stable host function table passed at load.
- Never hold the runtime lock while polling or invoking guest code.
- Add `ExtensionInstance::start_task/poll_task/release_task`.

Commits: WASM task ABI, then native task ABI.

### Phase 4: Move host call sites onto the scheduler

Status: implemented for typed commands and typed bottom-panel/audio-sub-editor
draws. Descriptor queries and legacy manifest contribution paths remain
synchronous.

Files:

- `notwig-ext/src/host.rs`, `bottom_panel.rs`, `sub_editor.rs`, `web/host.rs`
- `notwig-ext-api` macros

Deliver:

- `ExtensionHost` owns the global scheduler and an extension registry.
- Replace sync `ExtensionInstance::invoke` for descriptors, commands, and draws
  with `runtime.start_root(...)`.
- UI draw runs the chain to completion in the frame.
- Remove the macro `dispatch_extension` sync bridge and `block_on`.
- Remove the legacy thread router and its test.

Commit: `refactor: drive host extension calls through the scheduler`

### Phase 5: Cleanup, docs, ABI bump

Status: implemented. Legacy host command/panel paths and the legacy thread router
were removed; guest legacy exports remain for compatibility.

Deliver:

- Remove `TaskRuntime`, `TaskTransport`, `TaskDispatch`, `spawn`,
  `yield_now`, `cancel`, `block_on`, and the legacy router.
- Update `docs/03_development/19_extension_system.md`, API/macro READMEs, and
  the call graphs.
- Bump `ABI_VERSION` (10), rebuild tracked extension ZIPs in CI, update
  manifests and tests.
- Cross-package tests: WASM/native A→B→C, immediate completion, errors,
  reentrancy, target resolution.

Commits: `docs: document the polling ABI`, `feat: bump extension ABI for task
polling`.

## Risks

- Reentrancy: `host_call_start` mutates the runtime during a guest poll. Use
  take-out/poll/put-back or a call sink that does not hold locks across guest
  code.
- Native host imports need an ABI-stable function table; WASM imports are
  simpler.
- UI draws run whole chains; long chains block the frame by design.
- A `Pending` task without a pushed call is a bug; return an error in release
  and assert in debug.
- Keep the synchronous bridge until every host call site uses the scheduler.
