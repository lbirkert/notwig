# Your First Application

But enough theory. Let's write something.

I'm going to build a tiny app with a header, a sidebar, and a footer. The interesting part is that none of those pieces live in the shell. The shell only knows the traits and the point ids. Everything else is an extension, including the thing that draws the whole window.

## The contract

I keep my contracts in a separate module. It has no logic in it at all — just the shapes other people will implement:

```rust
use teilbar_ext::{Cx, ExtensionError, ExtensionPoint, UiBuilder, teilbar_ext_trait};

pub const EP_APP: ExtensionPoint<dyn AppDispatch> =
    ExtensionPoint::typed_single("demo.app");
pub const EP_HEADER: ExtensionPoint<dyn HeaderDispatch> =
    ExtensionPoint::typed_single("demo.header");
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");

#[teilbar_ext_trait]
pub trait App {
    async fn draw(&self, cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

#[teilbar_ext_trait]
pub trait Header {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

#[teilbar_ext_trait]
pub trait Status {
    async fn text(&self) -> Result<String, ExtensionError>;
}
```

Notice that `App` takes a `Cx`. That is the context Teilbar gives an implementation when it needs to call other points. `Header` and `Status` do not need it, so I left it out. You only declare what you need.

You may be wondering about `AppDispatch`, `HeaderDispatch`, and `StatusDispatch`. Those come out of `#[teilbar_ext_trait]`. I never implement them, and neither do you. They are just the generated types that make a point typed.

## The implementations

Here is the header:

```rust
pub struct HelloHeader;

impl Header for HelloHeader {
    async fn draw(&self, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        ui.label("Hello from an extension");
        Ok(ui)
    }
}
```

That is a complete extension. There is no registration attribute on the impl and no base class to inherit. It is a struct and a normal Rust trait implementation.

A status line is even smaller:

```rust
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}
```

## The shell

Now for the part that composes them. The shell is also an extension — it implements `App`:

```rust
impl App for Shell {
    async fn draw(&self, cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let header = cx.extension(EP_HEADER).draw(ui.child()).await?;
        ui.add(header);

        for status in cx.extensions(EP_STATUS)? {
            ui.label(status.text().await?);
        }
        Ok(ui)
    }
}
```

`cx.extension(EP_HEADER)` gives me one handle. `cx.extensions(EP_STATUS)` gives me all of them, because I declared that point as `many`. Both are typed, so if I write `status.draw(...)` by mistake, the compiler stops me. I like that: a typo in a point's role is a compile error, not a weird runtime failure.

## Wiring it up

For a program that lives entirely in one process, I can put the pieces together by hand:

```rust
let mut extension = Extension::new();
extension.register_extension(EP_HEADER, HelloHeader)?;
extension.register_extension(EP_STATUS, VersionStatus)?;
extension.register_extension(EP_APP, Shell)?;

let extension = extension.into_shared();
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);
```

`root_cx` gives me a context whose calls resolve locally. That is handy while I'm building an app and don't want to package anything yet.

## Painting the frame

The host owns the actual window. It hands a rectangle to `UiHost`, asks my root extension to build a tree, and paints the result:

```rust
egui::CentralPanel::default().show(ctx, |ui| {
    host.show(ctx, ui.max_rect(), |builder| {
        block_on(cx.extension(EP_APP).draw(builder)).unwrap_or_else(|error| {
            let mut fallback = UiBuilder::new(ui.max_rect(), Default::default());
            fallback.label(format!("draw error: {error}"));
            fallback
        })
    });
});
```

`block_on` is only here because my host is synchronous. If I were inside an async function, I would just write `.await`.

And that is an application. A few traits, a few points, a handful of implementations, and one place where the host paints. The full version is in `teilbar-example` if you want to poke at it.
