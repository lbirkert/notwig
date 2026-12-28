# Task Runtime

> **Historical:** The task scheduler, async extension traits, WASM/native hosts
> and RPC transport described here were removed when Teilbar moved to direct
> synchronous in-process calls. See
> [`Direct in-process calls`](../../../teilbar/docs/in-process.md). and Polling ABI

Status: implemented for typed interfaces at ABI version `10` on native and
browser targets. Typed commands, descriptors, bottom panels, and audio
sub-editors run through the host scheduler. Legacy `notwig_ext_invoke` exports
remain for older packages, but the host no longer uses them.

This page is the implementation reference for the host scheduler, the guest task
table, and the polling ABI. Author-facing recipes live in
[`02_extensions`](../02_extensions/00_overview.md).

## 1. Invariants

- One global host scheduler, never one runtime per extension.
- One execution stack: `Vec<Frame>` with `Frame::{Task(TaskId), Call(CallId)}`.
- A guest task returns `Pending` only after enqueuing exactly one host call.
- Calls are strict LIFO. The host runs a root call to completion.
- No `spawn`, `yield_now`, cancellation, timers, host I/O, parallel calls, or
  polling budget.
- The guest keeps only task futures. The host owns scheduling, call routing, and
  target resolution.
- `Cx` exposes only `extension` and `extensions`.

## 2. Components

```mermaid
flowchart LR
  subgraph Guest["Guest extension"]
    Tasks["Task table<br/>opaque futures"]
    Cx["Cx<br/>extension / extensions"]
    Imports["Host call imports<br/>call_start / call_poll / targets"]
  end

  subgraph Host["Host process"]
    Scheduler["ExtensionRuntime<br/>Frame stack + call table"]
    Bridge["SchedulerHost<br/>instances + routing"]
    Calls["HostCallState<br/>requests / replies / targets"]
    Instances["ExtensionInstance<br/>WASM or native"]
  end

  Cx --> Imports
  Imports --> Calls
  Scheduler --> Bridge
  Bridge --> Instances
  Bridge --> Calls
  Bridge --> Tasks
```

The guest exports `notwig_task_start`, `notwig_task_poll`, and
`notwig_task_release`. Native WASM guests import the host calls through
wasmtime; browser guests receive equivalent JavaScript imports backed by the same
`HostCallState`. Native shared libraries receive a `HostApi` function table
through `notwig_host_install`.

## 3. Frame stack

```mermaid
flowchart TD
  A["Frame::Task(A)<br/>caller running"] -->|A enqueues call to B| B["Frame::Call(B)<br/>on top"]
  B -->|start B| C["Frame::Task(B)<br/>replaces call frame"]
  C -->|B Ready| D["pop B<br/>store reply in call table"]
  D --> E["Frame::Task(A)<br/>caller is top again"]
  E -->|A polls reply| F["A Ready<br/>pop root"]
```

The stack is a flat call stack. A `Frame::Call` is short-lived: it either
completes synchronously or is replaced with the callee task frame.

```rust
enum Frame {
    Task(TaskId),
    Call(CallId),
}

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

## 4. Cross-package call

```mermaid
sequenceDiagram
  participant GA as Guest A
  participant RT as Extension Runtime
  participant Calls as HostCallState
  participant GB as Guest B

  RT->>GA: poll task A
  GA->>Calls: call_start(B, request)
  GA-->>RT: Pending
  RT->>Calls: take_requests
  RT->>RT: enqueue Frame::Call(B)
  RT->>GB: start_task(B)
  RT->>GB: poll_task(B)
  GB-->>RT: Ready(reply)
  RT->>Calls: complete(call, reply)
  RT->>GA: poll task A again
  GA->>Calls: call_poll(call)
  Calls-->>GA: Ready(reply)
  GA-->>RT: Ready(result)
```

The scheduler passes the guest’s original call id through
`CallSink::enqueue_at`. That keeps the guest call table and the scheduler call
table in sync without an extra mapping.

## 5. Author API

```rust
#[notwig_ext_trait]
pub trait SelectionExtension {
    async fn snapshot(&self) -> Result<SelectionSnapshot, ExtensionError>;
}

#[notwig_ext_impl(SelectionExtension)]
impl SelectionExtensionImpl {
    async fn duplicate(&self, cx: &Cx, request: Duplicate) -> Result<EditBatch, ExtensionError> {
        let selection = cx
            .extension(EP_NOTWIG_SELECTION)
            .snapshot()
            .await?;
        Ok(selection.duplicate(&request))
    }
}
```

`extension` resolves the single active implementation of a point.
`extensions` resolves all active targets through the host. There is no
`spawn`, `yield_now`, or `cancel`.

Rules that keep the model simple:

- async methods take `&self`; do not hold a `MutexGuard` or `RefMut` across
  `.await`;
- request and response payloads are owned bitcode bytes;
- a failed call is stored as an error reply and the caller unwinds normally;
- device DSP stays on the synchronous device ABI and never enters this runtime.

## 6. Wire types and ABI

```rust
pub struct HostCallRequest {
    pub target: RemoteTarget,
    pub trait_hash: u64,
    pub abi_version: u32,
    pub method: String,
    pub payload: Vec<u8>,
}

pub enum TaskPoll {
    Pending,
    Ready(Vec<u8>),
    Error(ExtensionError),
}
```

Guest exports:

| Export | Meaning |
| --- | --- |
| `notwig_task_start(host_task, request)` | start one guest task |
| `notwig_task_poll(task)` | poll it; returns serialized `TaskPoll` |
| `notwig_task_release(task)` | release the task table entry |

Host calls:

| Import | Meaning |
| --- | --- |
| `notwig.host.call_start` | queue a call from a guest task |
| `notwig.host.call_poll` | read a completed call result |
| `notwig.host.targets` | resolve the active targets of a point |

Native guests receive the same calls through `HostApi` and
`notwig_host_install`. The host requires `ABI_VERSION` `10` exactly.

## 7. Host bridge

`SchedulerHost` owns stable `ExtensionInstance`s and the shared
`HostCallState`. Its poll path is deliberately small:

```rust
fn poll_task(&mut self, extension: &str, guest_task: u64, calls: &mut dyn CallSink) -> TaskPoll {
    let poll = self.instance(extension)?.poll_task(guest_task);
    self.drain_calls(calls); // guest host calls -> Frame::Call
    poll
}

fn call_completed(&mut self, call: CallId, reply: &Result<Vec<u8>, ExtensionError>) {
    self.calls.complete(call.get(), TaskPoll::from(reply.clone()));
}
```

`start_root` runs the chain until the stack is empty. Typed commands, descriptor
queries, and typed UI draws call it from the host.

## 8. Current limits

- Call graphs are strictly sequential. `spawn`, timers, host I/O, `join`,
  `select`, parallel calls, and cancellation are intentionally unsupported.
- The host runs a root call to completion; there is no per-frame budget.
- Legacy `notwig_ext_invoke` guest exports remain for compatibility, but the
  host no longer uses them for typed commands, descriptors, or UI draws.
- Prebuilt extension ZIPs must be rebuilt for ABI `10`.
- Browser tasks are driven synchronously on the UI thread. The browser has no
  separate worker scheduler or fuel metering.
- The cross-package test uses WAT guests to exercise the real WASM task ABI and
  host calls. A Rust-authored package-to-package test is still desirable.
