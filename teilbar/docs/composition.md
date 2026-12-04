# Composition

So what happens when two extensions want the same slot?

This is the question I had to answer before I could call any of this composable. My rule is simple: the point decides, and the host has the final say.

## One or many

When I write a point I choose its cardinality. With `typed_many`, every registered implementation shows up. `cx.extensions(EP_STATUS)` returns them in registration order, and I can loop over them.

With `typed_single`, there is one active implementation. `cx.extension(EP_HEADER)` returns that handle. If two packs both contribute to a single point, the host decides which one wins using its own configuration. A pack never gets to say "pick me because I'm important". I didn't want priority to become an argument between packages.

## The difference between `add` and `replace`

Most of the time a pack just adds something:

```rust
pack.add(EP_STATUS, || VersionStatus);
```

That contributes one implementation. `add` takes a factory rather than a value because the extension should be created when the pack is loaded, not when the declaration is written.

Sometimes a pack really means to own a point. That is what `replace` is for:

```rust
pack.add(EP_STATUS, || VersionStatus);
pack.add(EP_STATUS, || BuildStatus);
pack.replace(EP_STATUS);
```

`replace` says: for this point, forget everyone else and use this pack's additions. Both additions can be different types — each `add` is independent.

A `replace` with no `add` is legal too. It clears the point and leaves it empty, so `cx.extensions(EP)` returns no handles. I use that when a pack needs to switch a feature off without editing another pack.

I follow one small convention in my own packs: `define` and `replace` go at the top of `build`, and `add` comes after. It makes a pack easy to skim.

## Dependencies

You only need `define` for points your pack owns. If you add to a point that the host declared, or one another pack declared, you don't define it — you just use it. Teilbar records that as a dependency.

The host waits until it has fetched registration data from every installed pack before it checks those dependencies. If a point doesn't exist anywhere, the load fails with a message naming the missing point. Doing it at the end matters: a pack may depend on a point that a later pack defines, and I don't want discovery order to decide whether that works.

To give you a feel for it:

```text
core pack    ──add──▶ demo.status
git pack     ──add──▶ demo.status        ──▶ both show up
title pack   ──replace──▶ demo.title     ──▶ only its additions remain
```

Nobody in that picture knows what the other packs contain. That is the part I was aiming for.
