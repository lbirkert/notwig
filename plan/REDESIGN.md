# App Design Review

Status: analysis only. The selected first target is the document edit/commit
pipeline.

The extension migration replaced several implicit bridges with one host-owned
protocol: one scheduler, one call/target model, explicit wire types, one state
machine, no parallel host paths, and end-to-end ABI tests. This page applies the
same review lens to the rest of the application.

The review asks four questions of each subsystem:

1. Are there multiple ways to reach the same state change?
2. Is there a hand-maintained mirror of a protocol or state?
3. Is background/async state implicit in flags and channels?
4. Does UI-thread code block on I/O, plugin loading, or process startup?

## 1. Ranked opportunities

| Rank | System | Main symptom | Effort | Risk |
| --- | --- | --- | --- | --- |
| 1 | Document edit/commit pipeline | Multiple commit paths; multi-step edits create many undo entries and rebuilds; partial failures | Medium | Low/medium |
| 2 | Engine control payload | `EngineData` and `EngineControlUpdate` mirror the same fields; ordering is encoded by special cases | Medium | Low |
| 3 | Background jobs and blocking work | Many channels/flags; failed imports leave pending state; plugin probes and engine start block the UI | Medium/large | Medium |
| 4 | Engine backend/session | Three build queues; native/wasm duplicated lifecycle; synchronous handshake | Large | High |
| 5 | Project save/load | Save mutates the document before the write succeeds; native/browser paths duplicate serialization | Medium | Medium |
| 6 | Application error type | `Result<T, String>` and string status fields lose error categories | Medium | Low |
| 7 | UI intent decomposition | 108 intent variants and a 956-line handler mix domains, jobs, and shell behavior | Large | Medium |
| 8 | Platform adapters | Native/web forks in audio, persistence, plugins, and extensions | Large | Medium/high |
| 9 | Docs/path hygiene | Contributor docs point at archived pages; some archived pages describe old ABIs | Small | Low |

## 2. First target: document edit and commit pipeline

### 2.1 Current shape

The current pipeline has two commit paths with different policies:

- `Workspace::apply`
  (`crates/notwig-app/src/workspace/commands.rs:9`)
- `Workspace::apply_batch`
  (`crates/notwig-app/src/workspace/commands.rs:208`)

`apply` special-cases transport, metronome-only edits, and undo recording by
matching on `CommandPayload`. `apply_batch` always records undo and does not
apply the transport/metronome exceptions. Both publish engine state differently.

Many user operations are implemented as repeated calls to `apply`:

- `group_tracks`
  (`crates/notwig-app/src/workspace/tracks.rs:85`)
- `duplicate_track`
  (`crates/notwig-app/src/workspace/tracks.rs:127`)
- `duplicate_chain_devices`
  (`crates/notwig-app/src/workspace/devices.rs:38`)
- `complete_audio_import`
  (`crates/notwig-app/src/workspace/assets.rs:411`)
- `add_audio_slice`
  (`crates/notwig-app/src/workspace/assets.rs:480`)

Each `apply` can record one undo entry and request one engine rebuild. A failed
later step leaves the earlier steps committed. The core apply path also clones,
validates, and allocates a revision for every command
(`crates/notwig-core/src/apply/dispatch.rs:18`), so `apply_batch` still clones
the document once per command.

Structural engine changes are classified twice: by
`CommandPayload::requires_plan_rebuild`
(`crates/notwig-core/src/protocol/commands.rs:268`) and by the engine messages
returned from apply. The app uses the payload classification; the core messages
also contain plan/schedule information.

### 2.2 The first proposal

The first proposal was:

> Add an app-level `EditTransaction` that owns a working document, buffers a
> list of `CommandPayload`s, and commits once. Add `core::apply_many` so a batch
> is cloned, validated, and revisioned once. Convert multi-step helpers to use
> one transaction.

This is directionally correct: one user action should produce one undo entry,
one revision, and one engine decision. But it is not the design to implement.

### 2.3 What is wrong with the first proposal

1. **A payload list cannot express read-after-write operations without
   becoming a working document.** `duplicate_track` must create a track, read
   its new chain ID, duplicate that chain, then create clips. `group_tracks`
   reads the group's children to compute each move index. Buffering payloads
   alone cannot do this. If the transaction exposes a draft to support these
   reads, it is no longer an `apply_many` batch; it is a session.

2. **`apply_many` has an unresolved validation tradeoff.** Validating only at
   the end allows intermediate states that may violate invariants. Validating
   after each command keeps the per-command full-project validation and clone
   cost. The proposal does not choose.

3. **It leaves engine classification in two places.** The transaction still
   needs to know whether any payload is structural. If it uses
   `requires_plan_rebuild`, the hand-maintained payload mirror remains. If it
   inspects engine messages, the app and core still disagree about what counts
   as structural.

4. **It does not model external effects.** Asset import, recording, plugin
   state blobs, and project save write files outside the document. A document
   transaction cannot roll those back. The async audio import failure already
   demonstrates the problem: the placeholder asset and pending marker survive a
   failed import, and save then refuses to run
   (`crates/notwig-app/src/workspace/assets.rs:377`,
   `crates/notwig-app/src/gui/audio.rs:276`,
   `crates/notwig-app/src/workspace/persistence.rs:25`).

5. **Undo policy remains an implicit match.** The proposal keeps
   `record_undo = !matches!(payload, ...)`. That is the same pattern the
   extension host removed: policy inferred from the shape of a message instead
   of stated by the caller.

6. **It has no place for operation outcomes.** A transaction returns only
   success/failure. Callers need created track/clip IDs, selection adjustments,
   notifications, and whether to open a plugin editor. Those are currently
   scattered around the helper and caller.

7. **It does not solve no-op, stale-revision, or coalescing semantics.** Some
   edits should not create history, some should coalesce (drag/parameter
   changes), and async extension edits should fail if the document changed
   under them. A payload batch has no explicit policy for any of these.

8. **It risks becoming a second command language.** The application would have
   `CommandPayload` for core and `EditTransaction` payload buffering for app
   policy, with subtle differences. That is the kind of parallel protocol the
   extension migration deliberately removed.

9. **It solves undo grouping, not the root cause.** The root cause is that a
   state change has no single semantic result containing the new document, the
   engine effect, the history decision, and the operation outcome.

### 2.4 Revised design: draft-based edit session

Use a **draft-based `DocumentEdit` session** instead of a buffered payload
batch.

The session:

- owns a cloned draft document and a base revision;
- applies commands directly to the draft through an in-place core path;
- exposes the draft for read-after-write decisions;
- accumulates one semantic engine effect;
- has an explicit undo policy;
- commits once: validate, allocate one revision, record one history entry,
  publish once, return the operation outcome.

External work is not forced into the document session. It is staged separately,
then committed as a document edit when the external resource is ready.

#### Core boundary

Split the current `core::apply` into two operations:

```rust
pub fn apply_in_place(
    doc: &mut ProjectDoc,
    payload: &CommandPayload,
) -> Result<ApplyOutcome, CoreError>;

pub fn finalize(doc: &mut ProjectDoc) -> Result<(), CoreError>;
```

- `apply_in_place` mutates the draft, does not clone, does not validate the
  whole document, and does not allocate a revision.
- `finalize` validates once and allocates the transaction revision.
- The existing `apply(doc, command)` becomes a compatibility wrapper that
  clones, calls `apply_in_place`, calls `finalize`, and returns the same result
  shape as today.
- Debug builds may validate after each `apply_in_place` to catch intermediate
  invariant violations early; release builds validate at commit.

`ApplyOutcome` must carry the engine decision instead of leaving the app to
re-derive it:

```rust
pub struct ApplyOutcome {
    pub engine: EngineEffect,
}

pub enum EngineEffect {
    None,
    Control(Vec<EngineMsg>),
    Structural,
}
```

The command implementation decides `Structural`; the app no longer calls
`CommandPayload::requires_plan_rebuild`. This is the same principle as the
extension contract: the producer states the semantic effect, the consumer does
not re-infer it from the payload's shape.

#### App session

```rust
pub struct DocumentEdit {
    base_revision: u64,
    draft: ProjectDoc,
    undo: UndoPolicy,
    engine: EngineEffect,
    changed: bool,
}

pub enum UndoPolicy {
    Record,
    Skip,
    // Coalesce(EditGroupId) is reserved for drag/parameter edits.
}

impl DocumentEdit {
    pub fn apply(&mut self, payload: CommandPayload)
        -> Result<ApplyOutcome, CoreError>;
    pub fn doc(&self) -> &ProjectDoc;
}

impl Workspace {
    pub fn begin_edit(&self, undo: UndoPolicy) -> DocumentEdit;
    pub fn commit_edit<T>(
        &mut self,
        edit: DocumentEdit,
        outcome: T,
    ) -> Result<T, EditError>;
}
```

Usage for a multi-step operation:

```rust
let mut edit = self.begin_edit(UndoPolicy::Record);
let new_track = self.create_track_into(&mut edit, TrackKind::Instrument)?;
self.duplicate_chain_devices_into(&mut edit, track.main_chain, new_chain)?;
self.duplicate_clips_into(&mut edit, track_id, new_track)?;
let outcome = CreatedTrack { track: new_track };
self.commit_edit(edit, outcome)?;
```

Helpers take `&mut DocumentEdit` and read the draft through `doc()`. They do not
call the public `Workspace::apply`, so they cannot accidentally commit halfway.

Commit rules:

- reject if `self.doc.revision != edit.base_revision`;
- reject if `finalize`/`validate` fails and leave `self.doc` and history
  untouched;
- skip dirty/history/engine work if `changed` is false;
- record one history entry using `UndoPolicy`;
- if `engine == Structural`, request one rebuild; otherwise publish one control
  update;
- return the caller's outcome (created IDs, selection hints, etc.).

`Workspace::apply` becomes `begin_edit(Record)` plus one `apply` plus commit.
Transport/metronome/preview call sites choose `UndoPolicy::Skip` explicitly.
`apply_batch` becomes a loop inside one session and should be removed from the
public surface once callers migrate.

#### External work

Do not model filesystem work as a document transaction.

- **Audio import:** stage the file in a temporary/pending location. Do not
  register the canonical asset or create the canonical clip until the import
  completes. Show a UI-only pending clip/notification while it runs. On success,
  commit one `DocumentEdit` that registers the asset and creates the clip; on
  failure, discard the staged file and leave the document untouched. If a
  provisional canonical asset is required for UX, it must use an explicit
  `StagedAsset` state and a compensating edit on failure.
- **Recording:** write capture data outside the document; commit the asset and
  clip once when recording stops.
- **Plugin state:** persist blobs outside the document; commit the state ref and
  dirty flag as a normal edit after the write succeeds.
- **Save:** use a separate save transaction: clone the document, prepare state
  refs/assets in staging, write atomically, then swap `doc`, `bundle`, and
  `dirty`. Do not mutate the live document before a successful write.

#### History and revisions

- One revision per committed session, not per payload.
- `UndoPolicy` is chosen by the caller and is not inferred from payload shape.
- `EngineEffect::Structural` is stored with the history entry so undo/redo use
  the same rebuild decision.
- Stale sessions are rejected; this also gives extension commands a natural
  revision check instead of the current checks in `gui/intents.rs`.

### 2.5 Migration plan

1. Add `core::apply_in_place`, `core::finalize`, and `ApplyOutcome`/
   `EngineEffect`; keep `core::apply` as a wrapper.
2. Add `DocumentEdit`, `UndoPolicy`, and `Workspace::begin_edit`/
   `commit_edit`.
3. Convert `Workspace::apply` and `apply_batch` to the session internally.
4. Convert multi-step helpers one at a time:
   `duplicate_track`, `group_tracks`, `duplicate_chain_devices`,
   `add_audio_slice`, `complete_audio_import`, and recording finalization.
5. Convert transport/metronome/preview call sites to `UndoPolicy::Skip`.
6. Retire `CommandPayload::requires_plan_rebuild` from app policy.
7. Add the import staging/rollback path.
8. Remove direct `Workspace::apply` calls from helpers once the session helpers
   exist.

### 2.6 Tests

- Duplicating a track creates one undo entry and one engine rebuild.
- Grouping tracks creates one undo entry.
- Duplicating a device subtree creates one undo entry.
- A failing later payload leaves the document, revision, history, and engine
  state untouched.
- A no-op session does not dirty the document or create history.
- A stale session is rejected.
- A structural session rebuilds once; a control session publishes once.
- Extension command edits remain one undo entry.
- Failed audio import leaves no placeholder asset, no pending marker, and an
  empty history entry set.
- Save failure leaves device state refs and asset URIs unchanged.

### 2.7 Non-goals

- Do not replace `ProjectDoc` or the editing algebra.
- Do not make every external effect part of the document transaction.
- Do not build a generic async framework before the concrete import, probe,
  and engine-start cases are fixed.
- Do not move canonical state into UI.
- Do not preserve `requires_plan_rebuild` as a second classification.

## 3. Pre-migration decisions for the first target

These decisions should be settled before changing code. The recommendations
below are proposals, not hidden defaults.

### 3.1 Blocking decisions

**D1 — First-migration scope.** In scope: the core in-place apply path,
`DocumentEdit`, `UndoPolicy`, `EngineEffect`, conversion of multi-step document
helpers, no-op handling, stale-edit detection, extension-effect batching, and
the related tests. Out of scope for the first pass: async asset-import staging,
project-save transactions, plugin metadata jobs, and the engine backend/session
abstraction. Add a narrowly scoped import rollback fix separately if the pending
import bug needs to be addressed before that later work.

**D2 — Core API shape.** Add:

- `apply_in_place(&mut ProjectDoc, &CommandPayload) -> Result<ApplyOutcome, CoreError>`;
- `finalize(&mut ProjectDoc) -> Result<u64, CoreError>`;
- keep `apply(&ProjectDoc, &Command) -> Result<ApplyResult, CoreError>` as a
  compatibility wrapper.

`apply_in_place` must not clone the document, allocate a revision, or add a new
full-document validation pass. Existing command-local validation inside apply
functions remains. `finalize` performs the full validation, preserves the
current `modified_utc` behavior, and allocates the one transaction revision. Do
not introduce a clock in `notwig-core`.

A provisional outcome shape is:

```rust
pub struct ApplyOutcome {
    pub changes: Vec<DocChange>,
    pub affected: AffectedSet,
    pub engine: EngineEffect,
    pub messages: Vec<EngineMsg>,
}
```

The app uses `engine`; `messages`, `changes`, and `affected` remain available
for the compatibility wrapper and future delta consumers.

**D3 — Validation policy.** Do not validate the whole document after every
command. Rely on existing command-local checks, validate once in `finalize`, and
add targeted tests for intermediate states that matter. A debug-only
`validate()` after each apply is acceptable in tests, not in the normal path.

**D4 — Engine effect taxonomy.** Replace the app-level structural match with a
core-produced effect:

```rust
pub enum EngineEffect {
    None,
    Sync,
    Transport { all_notes_off: bool },
    Metronome,
    Structural,
}
```

Recommended meanings:

- `Structural`: request one engine rebuild.
- `Transport`: publish transport from the final document; `all_notes_off` comes
  from stop/pause semantics.
- `Metronome`: publish only the metronome state.
- `Sync`: publish schedule, track state, parameters, and automation without a
  transport update.
- `None`: no engine publish.

Aggregation for a transaction: `Structural` wins; otherwise `Transport` wins;
otherwise `Sync`; `Metronome` only when every effect is `Metronome`/`None`;
otherwise `None`. `SetTransport` that only changes the metronome emits
`Metronome`; other transport edits emit `Transport`. `SetRecording` emits
`Sync`. The existing `EngineMsg` values can remain in `ApplyOutcome` for
compatibility and tests, but the app must use `EngineEffect`.

**D5 — Structural classification.** Move the current
`CommandPayload::requires_plan_rebuild` list into the core command dispatch so
each command states its `EngineEffect`. Remove the app's use of
`requires_plan_rebuild`; deprecate or delete the payload method after tests are
updated. Do not keep a second structural classification in the app.

**D6 — Revision and stale edits.** One changed transaction allocates one
`ProjectDoc` revision. A no-op allocates none. Do not change the current
historical behavior of `ProjectDoc.revision` across undo/redo in the first pass.
Instead add a non-persisted, monotonic `Workspace::edit_epoch` that increments
on every committed edit, undo, and redo. `DocumentEdit` captures the epoch and
rejects commit if it changed. Do not bump the epoch for the per-frame
`sync_playhead_for_save` update while playback runs, or long-running extension
commands would always be rejected during playback. Long term, extension contexts
should use the epoch for stale checks instead of `doc.revision`.

**D7 — Undo and dirty policy.** Use an explicit

```rust
pub enum UndoPolicy {
    Record,
    Skip,
    // Coalesce(EditGroupId) is reserved for later drag/parameter work.
}
```

`Dirty` is independent of undo: a changed `Skip` edit still dirties the project,
matching current transport behavior. Transport, seek, loop, metronome, recording,
and preview-like edits use `Skip`; content edits use `Record`. Do not infer undo
policy from the payload variant.

**D8 — No-op handling.** At commit, compare the draft against the current
canonical document (`ProjectDoc` implements `PartialEq`). If equal, skip dirty,
history, revision, and engine publication, and return the caller's outcome.
This centralizes no-op detection and avoids extra command-specific flags.

**D9 — Error model.** Use a small internal error at the session boundary:

```rust
pub enum EditError {
    Stale,
    Core(notwig_core::CoreError),
}
```

An error poisons the session; later `apply` calls and commit fail. Public
`Workspace` wrappers may still map to `String` in the first migration to avoid a
broad API break. Do not silently continue after a failed apply.

**D10 — Helper and API ownership.** The session owns the draft document only.
It does not hold `&Workspace`, because helpers need to read workspace state while
mutating the session. Use:

```rust
let mut edit = self.begin_edit(UndoPolicy::Record);
self.duplicate_track_into(&mut edit, track_id)?;
self.commit_edit(edit, outcome)?;
```

Helpers become `Workspace` methods taking `&mut DocumentEdit`. Do not expose
`doc_mut`; all document mutation goes through `DocumentEdit::apply`. Do not nest
`begin_edit` calls. If a helper needs another helper, it calls the `_into`
variant.

**D11 — Direct document mutations.** Keep `sync_playhead_for_save`,
`set_sample_rate`, `store_plugin_state`, recovery assignment, and similar
external-state paths out of the first transaction migration. `set_sample_rate`
and recovery must bump `edit_epoch`; plugin state should do so when it changes
the document's state ref. Do not bump the epoch for the playhead-only save sync
during playback. `set_sample_rate` and save/plugin state will get their own
staged-resource design later.

**D12 — Assets and plugin state.** Asset-map publication is currently separate
from document apply (`prepare_asset`). For the first migration, keep
`prepare_asset` as an explicit post-commit call, or add a narrow
`CommitPolicy::publish_assets` flag; do not silently fold file/state I/O into
`DocumentEdit`. Plugin state blobs remain external. The async import staging
design is deferred, except for a rollback fix if needed.

**D13 — State delta.** Decide whether `DocumentEdit` accumulates a `StateDelta`.
Recommendation: accumulate `DocChange`s and `AffectedSet`s from
`ApplyOutcome`, then produce one `StateDelta` with the final revision at commit.
This preserves the existing semantic output without requiring a consumer today.
If that adds too much first-pass surface, omit it from `DocumentEdit` and keep it
only on the one-command compatibility wrapper.

**D14 — Compatibility.** Keep `Workspace::apply` and `Workspace::apply_batch`
signatures during migration, implemented through `DocumentEdit`. Keep
`notwig-core::apply` and `ApplyResult` unchanged for existing tests and one-shot
callers. Remove helper calls to public `apply` only after their `_into` variants
exist.

**D15 — Documentation.** After the implementation lands, update the editing flow
in `docs/03_development/00_architecture.md` and either restore a stable
`03_editing.md` page or add a focused "document commit" development page. The
current editing pages live under `docs/archive/` and should not be treated as
current guidance.

### 3.2 Draft API contract

```rust
pub struct DocumentEdit {
    base_epoch: u64,
    draft: ProjectDoc,
    changes: Vec<DocChange>,
    affected: AffectedSet,
    engine: EngineEffect,
    undo: UndoPolicy,
    poisoned: bool,
}

pub struct CommitPolicy {
    pub undo: UndoPolicy,
    pub preserve_playhead: bool,
    pub publish_assets: bool,
}

impl DocumentEdit {
    pub fn apply(&mut self, payload: CommandPayload)
        -> Result<ApplyOutcome, EditError>;
    pub fn doc(&self) -> &ProjectDoc;
}

impl Workspace {
    pub fn begin_edit(&self, undo: UndoPolicy) -> DocumentEdit;
    pub fn commit_edit<T>(
        &mut self,
        edit: DocumentEdit,
        outcome: T,
    ) -> Result<T, EditError>;
}
```

`commit_edit` order:

1. reject a poisoned session or a stale `base_epoch`;
2. compare `draft` with `self.doc` and return early on no-op;
3. call `finalize` (validate, allocate one revision);
4. apply the one engine decision:
   `Structural` -> rebuild, `Transport`/`Metronome`/`Sync` -> one publish,
   `None` -> no publish;
5. record one history entry using `UndoPolicy` and the structural flag;
6. set `self.doc`, `dirty`, and `edit_epoch`;
7. return the caller's outcome.

### 3.3 Migration phases

1. **Core scaffolding.** Split `apply` into `apply_in_place`/`finalize`, add
   `ApplyOutcome` and `EngineEffect`, keep the wrapper, and add core tests for
   effect classification and one-revision finalization.
2. **Session scaffolding.** Add `DocumentEdit`, `CommitPolicy`, `UndoPolicy`,
   `EditError`, `Workspace::begin_edit`/`commit_edit`, and no-op/stale handling.
   Implement `Workspace::apply` and `apply_batch` through the session.
3. **Track workflows.** Convert `create_track_with_parent` usage,
   `group_tracks`, and `duplicate_track` to `_into` helpers. Assert one undo and
   one rebuild per action.
4. **Device and clipboard workflows.** Convert `duplicate_chain_devices`,
   `set_devices_active`, `cut_devices`, and `paste_devices`. Plugin-state maps
   stay external and are rolled back on failure.
5. **Clip and recording workflows.** Convert `add_audio_slice`,
   `complete_audio_import`, and `finish_audio_recording`. Preserve the external
   file/state operations and commit the document once.
6. **Extension effects.** Route `apply_command_effect` through one session;
   apply `CommandUiRequest`s only after a successful commit; keep the existing
   revision checks until the epoch migration.
7. **Cleanup.** Remove app use of `requires_plan_rebuild`, remove helper calls
   to public `apply`, and update the docs.

### 3.4 Acceptance tests

- `duplicate_track` creates one undo entry and at most one rebuild.
- `group_tracks` creates one undo entry.
- `duplicate_chain_devices` creates one undo entry for the whole subtree.
- `add_audio_slice` creates one undo entry, not one for entering slice mode and
  another for appending.
- `complete_audio_import` commits the asset and clip-range updates together.
- A failing later payload leaves document, history, epoch, engine state, and
  dirty flag unchanged.
- A no-op edit leaves revision, history, engine requests, and dirty unchanged.
- A stale edit is rejected.
- `EngineEffect` aggregation covers structural, transport, metronome, sync, and
  none cases.
- Existing `core::apply` and `ApplyResult` tests continue to pass.
- Existing extension command and batch undo tests continue to pass.

### 3.5 Deferred until after the first migration

- Async import staging and UI ghost/pending clip behavior.
- Save transaction and background autosave.
- Plugin metadata asynchronous probing.
- Engine backend/session abstraction.
- Undo coalescing for drags and parameter changes.
- Migrating extension contexts from `doc.revision` to `edit_epoch`.
- Generic `StateDelta` consumers or collaboration/replication.

## 4. Other opportunities

### 3.1 Engine control protocol

`EngineControlUpdate` (`crates/notwig-engine/src/control.rs:81`) and
`EngineData` (`control.rs:103`) mirror the same fields. `drain_control_update`
(`control.rs:184`) and the remote `apply_control`
(`crates/notwig-app/src/engine_process/worker.rs:317`) repeat the mapping.
Adding a control requires four coordinated edits.

Target: an ordered `EngineCommand`/`EngineCommandBatch` applied by one function
for both the local exchange and IPC. Keep `PreparedRuntime` local-only. This
removes the field mirror and makes transport/schedule ordering explicit.

### 3.2 Background jobs and blocking work

`NotwigApp` owns many separate channels and flags
(`crates/notwig-app/src/gui/mod.rs:120`; poll fan-out at `gui/mod.rs:543`).
Import failure leaves pending state (`gui/audio.rs:276`,
`workspace/assets.rs:377`). Plugin metadata probing is synchronous and can block
for 30 seconds (`workspace/devices.rs:243`,
`plugins/native.rs:98`). Engine startup blocks on the handshake and device open
(`engine_process/parent.rs:67`).

Target: a small job supervisor with typed jobs, job IDs, explicit
running/failed/cancelled states, cancellation/stale-result handling, and
rollback hooks. Use the existing `BuildQueue`
(`crates/notwig-app/src/engine_build.rs:190`) as the starting point for a
latest-wins job primitive. Move plugin metadata probing and engine startup off
the UI thread immediately.

### 3.3 Engine backend/session

Engine lifecycle is split across `EngineBuild`, `EngineProcessBuild`
(`crates/notwig-app/src/engine_build.rs`), `Workspace` engine fields
(`crates/notwig-app/src/workspace/mod.rs:54`), `EngineClient`/`AudioService`
(`crates/notwig-app/src/gui/audio.rs:80`), and a third build queue inside
`EngineWorker`.

Target: one `EngineBackend` and `EngineSession` state machine
(`Stopped`, `Starting`, `Running`, `DeviceLost`, `Crashed`, `Restarting`) with
in-process, child-process, and browser implementations. Do this after the
control protocol and job supervisor.

### 3.4 Save/load

`Workspace::save` mutates state refs and copies assets before writing
(`crates/notwig-app/src/workspace/persistence.rs:31`). Browser bundle writing
duplicates the same serialization. Target: a `ProjectStore` with a staged save
plan and one native/browser serialization path.

### 3.5 Application errors

`Workspace` and many app helpers return `Result<T, String>`. Target an
`AppError` with kind, source, and user message. This is broad but mechanical and
pairs well with typed job results.

### 3.6 UI intents

`UiIntent` has 108 variants (`crates/notwig-ui/src/intent.rs:42`) and
`handle_intent` is 956 lines (`crates/notwig-app/src/gui/intents.rs`). Split
domain edits, shell actions, and job starts after the document and job
protocols are stable.

## 5. Recommended order

1. Document edit session, core in-place apply, explicit engine effect.
2. Engine control command batch.
3. Import rollback, async plugin metadata, non-blocking engine start, then the
   general job supervisor.
4. Engine backend/session.
5. Save/load transaction.
6. Application errors and UI intent decomposition.

The first implementation should be the draft-based `DocumentEdit` session, not
the earlier `apply_many` batch. The session must be the only place that decides
undo, revision, engine rebuild, and commit success.
