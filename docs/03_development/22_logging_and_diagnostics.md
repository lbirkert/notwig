# Logging and Diagnostics

Notwig uses `tracing` as the single diagnostic channel. Logs are a product
surface, not a debugging afterthought: they should let a maintainer reconstruct
what the app, engine, plugins, and extensions did without asking the user to
reproduce the problem.

Related: [`Engine Process and Supervision`](15_engine_process_and_supervision.md),
[`Plugins`](16_plugins.md), and
[`Extension System`](19_extension_system.md).

## 1. Mental model

There are three kinds of output:

- **User-facing notifications** explain an outcome and what to do next.
- **Logs** are the durable diagnostic record for maintainers.
- **Metrics/snapshots** are structured runtime state used by the UI.

Every user-visible error must also be logged. A dismissable notification must
never be the only record of a failure.

```mermaid
flowchart LR
  A[Application, engine, plugin, extension events] --> B[tracing subscriber]
  B --> C{Console layer}
  B --> D{File layer}
  D --> E[Log writer thread]
  E --> F[(app-*.log / engine-*.log)]
  C --> G[stderr]
  H[Helper child stderr] -->|captured by parent| B
```

Formatting happens synchronously so fields are captured correctly, but the
complete event is moved to a dedicated writer thread. A slow disk must never
stall a producer thread.

## 2. Destinations

Native builds write files under the Notwig app directory:

| Platform | Directory |
| --- | --- |
| macOS | `~/Library/Application Support/notwig/logs/` |
| Linux | `$XDG_CONFIG_HOME/notwig/logs/` or `~/.config/notwig/logs/` |
| Windows | `%APPDATA%\notwig\logs\` |

Each process run creates one file:

| Process | Pattern | Covers |
| --- | --- | --- |
| App / CLI | `app-YYYYMMDD-HHMMSSZ-<pid>.log` | UI, workspace, audio device, extensions, project, render, plugin catalog, autosave/recovery |
| `engine-host` child | `engine-YYYYMMDD-HHMMSSZ-<pid>.log` | Engine startup, audio device, runtime builds, plugin DSP/editor hosting, recording, child errors |

The same directory also holds `audio.json`, `extensions.json`, `extensions/`,
`projects.json`, and `shortcuts.json`. Disposable caches live in the platform
cache directory (`~/Library/Caches/notwig/` on macOS, `~/.cache/notwig/` on
Linux).

Browser builds store logs in OPFS at `notwig/logs/app-<timestamp>.log`. OPFS is
asynchronous, so browser logging formats synchronously into a bounded buffer and
the frame loop flushes with `logging::flush_web`.

## 3. Levels and filters

| Destination | Default filter | Override |
| --- | --- | --- |
| Native console (`stderr`) | `info` | `RUST_LOG` |
| Native app/engine file | `debug` | `NOTWIG_LOG` |
| Browser console | `info` | none |
| Browser OPFS file | `debug` | none |

Use the levels consistently:

| Level | Use for | Examples |
| --- | --- | --- |
| `error` | A requested operation failed and the user cannot continue as intended. | Project save failed, engine child lost, plugin load failed, extension load failed |
| `warn` | A recoverable degradation or suspicious condition. | Plugin timeout, editor open failed, device open retried, extension registration mismatch, dropped audio block |
| `info` | A user-actionable lifecycle milestone or a durable outcome. | Startup and log path, project opened/saved, audio device opened, plugin scan finished, engine child ready, render finished, extension loaded |
| `debug` | Internal state transitions useful when investigating. | Engine build request/install, command apply, undo/redo, clipboard, plugin probe, extension registration details, editor open/close |
| `trace` | High-volume detail for a narrow reproduction. | Per-block parameter traffic, per-frame extension invoke success, per-event routing detail |

`info` is deliberately narrow. Hot paths and per-frame or per-block events must
not log at `info`. Use `NOTWIG_LOG=trace` temporarily when `debug` is not enough.

## 4. Structured fields

Prefer structured fields over interpolated prose. A maintainer should be able to
grep or filter by entity:

| Field | Meaning |
| --- | --- |
| `extension` | Extension id, for example `notwig.ext.devices` |
| `point` | Extension point id |
| `implementation` | Implementation id or device type id |
| `trait_hash` / `abi_version` | Structural interface hash and ABI version |
| `plugin` / `format` / `type_id` | Hosted plugin identity |
| `device` | Device instance id/type |
| `track` / `clip` / `asset` | Project entities |
| `project` / `revision` | Open project identity and document revision |
| `job` / `build` / `generation` | Async build or render identity |
| `pid` / `process` | Process identity (`app`, `engine-host`, helper child) |
| `elapsed_ms` | Duration for scans, loads, builds, renders |
| `count` | Bounded result count (plugins, descriptors, edits) |
| `error` | Error value, preferably typed/`Display` |
| `truncated` | Set when text was capped |

Rules:

- Never log audio samples, full panel payloads, full plugin state blobs, project
  contents, or secrets/license data.
- Cap user/extension text (the host caps guest log text at 8 KiB).
- Log ids, counts, sizes, and durations rather than large contents.
- Keep field names stable; dashboards and debugging habits depend on them.

Recommended shape:

```rust
tracing::info!(
    extension = %extension_id,
    target = %target,
    "extension loaded"
);

tracing::debug!(
    build = %build_id,
    reason = %reason,
    elapsed_ms,
    "engine build installed"
);

tracing::warn!(
    plugin = %type_id,
    format = %format,
    error = %error,
    "plugin prepare failed"
);
```

Use `%field` for `Display` values and `?field` for debug values. A span is useful
when several events belong to one operation:

```rust
let span = tracing::info_span!(
    "engine_build",
    build = %build_id,
    reason = %reason,
);
let _entered = span.enter();
```

Do not enter a span on the audio thread. Prefer a single event with stable
fields over a span when the operation is one line.

## 5. What to log by subsystem

### Startup and shutdown

| Event | Level | Essential fields |
| --- | --- | --- |
| App starts | `info` | version, platform, log path |
| Config loaded/migrated | `debug` | config path, migrated keys |
| Audio device opened | `info` | driver, device name, sample rate, channels, block size |
| Audio device closed/reopened | `info` / `warn` | reason, old/new format |
| Engine child ready | `info` | pid, protocol version |
| Engine child lost | `error` | exit status, last stderr summary |
| Clean shutdown | `info` | uptime, active project |
| Shutdown waited for editor/state flush | `debug` / `warn` | elapsed, remaining editors |

### Projects, autosave, recovery

| Event | Level | Essential fields |
| --- | --- | --- |
| Project open/load | `info` | project path, elapsed, schema version |
| Project save | `info` | path, elapsed, revision |
| Autosave written | `debug` | revision, path |
| Autosave skipped/failed | `warn` | reason |
| Recovery offered/used/discarded | `info` | snapshot revision, path |
| Missing asset or load issue | `warn` | asset id/path, issue |
| Lock contention / stale lock | `warn` | path, pid/owner |

### Audio engine

| Event | Level | Essential fields |
| --- | --- | --- |
| Build requested | `debug` | build id, reason, changed topology |
| Build started/finished/discarded/failed | `debug` / `warn` | build id, elapsed, device/plugin counts |
| Prepared runtime installed | `debug` | build id, generation, latency |
| Transport play/stop/seek/loop | `debug` | position, tempo, loop |
| Audio overload/underrun/dropout | `warn` | block size, device block, drop count, xrun count |
| Device fault / plugin process error | `warn` / `error` | device, plugin, status, block |
| Render start/finish | `info` | format, duration, sample rate, channels, output path |
| Render failure | `error` | format, path, error |

### Plugins

| Event | Level | Essential fields |
| --- | --- | --- |
| Scan started/finished | `info` | format set, roots count, descriptor count, elapsed |
| Scan skipped/blacklisted plugin | `debug` | format, path/uid, reason |
| Probe started/finished | `debug` | format, type id, elapsed |
| Probe timeout/crash | `warn` | format, type id, timeout, exit |
| Load/prepare | `debug` | format, type id, sample rate, block size |
| Load/prepare failure | `warn` / `error` | format, type id, error |
| State saved/restored | `debug` | format, type id, bytes, mismatch |
| Editor open/close | `debug` | format, type id, window/backend |
| Editor open/focus/capture failure | `warn` | format, type id, backend, error |
| Helper child stderr line | `debug` | child process, line (bounded) |

### Extensions

| Event | Level | Essential fields |
| --- | --- | --- |
| Discovery/load start | `info` | extension id, target |
| Manifest rejected / fallback target | `warn` | path, target, error |
| Loaded extension summary | `info` | id, version, devices, interfaces, status |
| Preload/load failure | `warn` / `error` | extension id, target, error |
| Point/implementation registration | `debug` | extension, point, implementation, trait id |
| Trait id mismatch | `warn` | point, expected, actual, extension |
| Typed invoke | `trace` | extension, target, trait id, method |
| Typed invoke failure | `warn` | extension, target, trait id, method, error |
| Panel draw failure | `warn` | extension, panel/editor id, error |
| Unload/teardown failure | `warn` | extension, error |

### Browser and OPFS

| Event | Level | Essential fields |
| --- | --- | --- |
| OPFS init/open failure | `warn` | path, error |
| Log flush failure | `warn` | queued bytes, dropped lines, error |
| Web extension load | `info` / `warn` | extension id, target, status |

## 6. Lifecycle schemas

### Plugin scan and probe

```mermaid
sequenceDiagram
  participant UI as UI PluginCatalog
  participant Child as scan/load child
  participant Log as app log

  UI->>Log: plugin scan started (info)
  UI->>Child: spawn scan-plugins
  Child-->>UI: cache JSON + descriptor count
  Child-->>Log: stderr lines forwarded (debug)
  UI->>Log: plugin scan finished (info, elapsed, count)
  UI->>Child: spawn load-plugin for metadata
  Child-->>UI: NOTWIG_PLUGIN_METADATA
  Child-->>Log: stderr lines forwarded (debug)
```

The helper's `stdout` is a data channel and must stay machine-readable. All
diagnostics go to `stderr`; the parent forwards non-empty lines through
`tracing` at `debug`.

### Extension load and typed call

```mermaid
sequenceDiagram
  participant Host as Extension host
  participant Guest as Guest extension
  participant Log as app log
  participant UI as UI thread

  Host->>Log: discovery/load start (info, extension)
  Host->>Guest: notwig_ext_preload / notwig_ext_load
  Guest-->>Host: registrations
  Host->>Log: registered points/devices/extension traits (debug)
  Host->>Log: extension loaded (info, summary)
  UI->>Host: draw / execute
  Host->>Guest: scheduler start and poll task
  Guest-->>Host: TaskPoll (Pending on a host call, then Ready)
  Host->>Log: invoke failure (warn) or success (trace)
```

## 7. Real-time and performance rules

- The audio callback must never format, lock, allocate, or write a log line.
- Engine DSP logs only from IPC, worker, loader, and editor threads.
- File logging formats synchronously, then hands the event to the writer thread.
- Browser buffering is bounded to 2 MiB between flushes; if OPFS cannot keep up,
  lines are dropped rather than growing memory without bound.
- Child stderr forwarding is line-bounded; a child cannot flood the app log with
  an unbounded line.

## 8. Diagnostics recipes

### “Audio clicks or drops out”

Look at the engine log for block size, device block, sample rate, and
build/prepared-runtime events; search for `overload`, `underrun`, `drop`, and
device/plugin faults. Compare the `info` device-open line with the `warn` xrun
lines and note whether a rebuild or plugin load happened at the same time.

### “A plugin crashes or fails to load”

Start with the plugin `warn`/`error` lines and the forwarded helper `stderr`.
Check whether the failure is scan, probe, load, prepare, process, or editor
open. The format, type id, and path/uid identify the failing plugin.

### “An extension does not appear or fails to load”

Look for manifest rejection, fallback-target, preload/load failure, and trait-id
mismatch lines. The extension id and target identify the package; the trait id
identifies an interface version mismatch. If it loaded but a panel is blank,
search for the typed invoke or panel-draw `warn`.

### “The engine child disappeared”

The app log has the child exit status and the last forwarded engine lines; the
engine log has the child-side detail. The restart overlay is user-facing only;
the diagnostic record is in these two files.

## 9. Adding a log line

Before adding a log, decide:

1. **Audience:** is this for a user-visible notification, a maintainer, or a
   reproducible trace?
2. **Level:** would this be useful with `info` only, or is it internal `debug`?
3. **Fields:** can the event be filtered by extension/plugin/device/project ids?
4. **Cost:** is it on the audio/real-time path or a per-frame path? If yes, do
   not format or allocate; prefer a counter/status surfaced elsewhere.
5. **Privacy:** no payloads, project contents, state blobs, or secrets.

Prefer one well-structured event over several prose lines.
