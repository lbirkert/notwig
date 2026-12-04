# Philosophy

Teilbar is opinionated about one thing: **an application is a composition of
extensions**. There is no privileged core object. Your shell, your header, your
sidebar, and every feature contributed by a third party meet in exactly the
same way — through a trait and an extension point.

That single rule buys you a lot:

- **Small contracts.** An extension only needs to know the trait it implements.
  It does not need to know your application types.
- **Replaceable pieces.** A point can accept many contributions, or be claimed
  by one. Changing a feature means changing an implementation, not rewiring the
  app.
- **Plain Rust.** You write normal `impl Trait for Type` blocks and normal
  `async fn` methods. The generated code is plumbing, not a new language.
- **No hidden application state.** The host owns the decisions. Teilbar routes
  calls and builds UI trees; it does not decide what a "project" or a "track"
  is.

The UI follows the same idea. Extensions do not receive a pointer to the host
window. They receive a `UiBuilder`: a small, owned description of what they want
to draw. The host places those descriptions into one scene and paints it. No
extension can reach into another extension's widgets.

## Simplicity is a feature

Teilbar is not trying to be a complete application framework. It does one job:
connect independent implementations to slots you define. When a concept can be
expressed as a trait, a point, and a function call, Teilbar stops there.

The rest of this book stays on that level. You will see a few attributes, but
you will not see dispatch tables, ABI versions, or bitcode envelopes — those
are implementation details, and they stay in the reference section.
