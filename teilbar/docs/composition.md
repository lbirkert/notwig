# Composition

The interesting part of an extendable application is what happens when several
extensions want the same slot. Teilbar keeps the rules small and explicit.

## Many or one

`typed_many` points collect every implementation. `cx.extensions(EP)` returns a
vector of handles, in registration order.

`typed_single` points resolve to one implementation. `cx.extension(EP)` returns
that handle. If two packs contribute to a single point, the host decides which
one wins using its own configuration — priority is never claimed by a pack.

## `add` and `replace`

Inside a pack, `add` contributes one implementation:

```rust
pack.add(EP_STATUS, || VersionStatus);
```

`replace` is a point-level policy. It says: for this point, discard every other
registration and use this pack's additions instead.

```rust
pack.add(EP_STATUS, || VersionStatus);
pack.add(EP_STATUS, || BuildStatus);
pack.replace(EP_STATUS);
```

Both additions may be different types. A `replace` with no `add` on that point
is legal: it leaves the point empty, and `cx.extensions(EP)` returns no handles.

Follow the convention: put `define` and `replace` calls at the top of `build`,
then the `add` calls.

## Dependencies

You only need `define` for points your pack owns. If you `add` or `replace` a
point defined by the host or by another pack, that point becomes a dependency.

Teilbar waits until it has fetched registration data from every installed pack,
then checks every dependency. A pack that uses an unknown point fails to load
with a message naming the missing point.

## A worked shape

Imagine an application with a status bar:

- the host defines `demo.status` as a many-point;
- a "core" pack adds a version line;
- a "git" pack adds a branch line and calls `replace(EP_STATUS)` on a separate
  single-point used by the title bar.

The host sees both contributions on `demo.status` and one claim on the title
point. Nothing in either pack knows the other exists.
