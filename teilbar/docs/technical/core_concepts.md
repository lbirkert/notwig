# Core concepts

This is the reference section. For a guided introduction, start with
[the book's introduction](../introduction.md).

Teilbar has five concepts. Loading, scheduling, UI composition, and the wire
protocol are machinery built on top of them; none of them is a core concept.

## The five concepts

| Concept | Definition |
| --- | --- |
| Extension Trait | Shared API definition for Extensions. |
| Extension Point | A slot for Extensions that implement a specific Extension Trait. |
| Extension | Something that binds on an Extension Point. |
| Extension Instance | An Extension that implements a specific Extension Trait. |
| Extension Pack | A collection of Extension modifications made to the application. |

Read them in dependency order: a **Trait** defines a contract, a **Point** is a
slot typed by that contract, an **Extension** binds on that slot, an
**Extension Instance** is that binding in its live role, and a **Pack** is how
Extensions reach the application.

```text
Extension Trait  ──types──▶  Extension Point ──receives──▶ Extension
                                                     │
                                                     └──once bound──▶ Extension Instance

Extension Pack ──carries──▶ Extension
```

## Extension Trait

The shared API definition for Extensions. It states what an implementation
must provide. It is a contract, not a slot, and it does not run anything.

Both sides compile against the same Trait definition: the host that declares
the Point and the Extension that fills it. Every Point is typed by one specific
Trait.

## Extension Point

A slot for Extensions that implement a specific Extension Trait. The Trait is
what makes a binding type-correct: an Extension binds on a Point by
implementing that Point's Trait.

A slot has a capacity — how many Instances it accepts. More Extensions than a
Point can accept is a normal situation, not an error; the host resolves it with
host-defined priority (see [Extension Pack](#extension-pack)).

## Extension and Extension Instance

An **Extension** is something that binds on an Extension Point. An **Extension
Instance** is an Extension that implements a specific Extension Trait — the same
thing, seen in its bound role: on a Point, through a Trait, live in the
application.

The two terms are one-to-one. Every Extension that binds is exactly one
Extension Instance; there is no unbound Instance and no Extension that yields
several Instances. The distinction is which question you are answering:

- *What does the application contain?* → Extensions.
- *What is live on this Point?* → Extension Instances.

Use **Extension** when talking about what a Pack contributes. Use **Extension
Instance** when talking about what a Point holds.

## Extension Pack

A collection of Extension modifications made to the application. A Pack is the
unit of deployment and installation: the thing you ship, discover, and install.
Installing a Pack applies its modifications — its Extensions become available to
bind on the Points the host exposes.

A Pack is not privileged. The host owns the Points and the rules; Packs supply
Extensions against those rules. A Pack's modifications are its Extensions; what
a modification does — fill an empty slot or compete for an occupied one — is
decided by the Point and the host, not by the Pack.

**Extension Pack replaces the old term *package*.** Older material used
"package" for the deployable unit; the concept is now "Extension Pack" and
"package" is retired from Teilbar's vocabulary.

In code, one `#[teilbar_ext_pack]` function declares a Pack through an
`ExtensionPackBuilder`: `define` and `replace` come first, declaring Points and
claims; `add` then contributes Extensions with factories. A claim made with
`replace` means this pack's additions replace all existing implementations on
that Point. A `replace` without any
`add` on that Point leaves it empty, and resolving that Point returns no
Instances. Points used without `define` are dependencies; the host
rejects a Pack whose dependencies are not defined by the host or another Pack.

**Conflicts are expected.** Two Packs may contribute Extensions to the same
Point. The host decides precedence through host-defined priority. Priority is
host configuration, not a rank a Pack claims for itself. A single-capacity Point
binds the winner; a multi-capacity Point accepts the contributors.

## Worked example

A host declares one Point, `ui.shell`, typed by the Trait `Shell`.

Pack A contributes one Extension implementing `Shell`. Pack B contributes one
Extension implementing the same Trait. Both bind on `ui.shell`, so the
application now holds **two Extensions and two Extension Instances** — one for
each contribution.

If `ui.shell` accepts many Instances, both are live. If it accepts one, the
host's priority configuration decides which of the two Instances binds.

## Scope

This page defines vocabulary only. Lifecycle, manifests, host integration,
typed calls, UI composition, and ABI are covered separately.
