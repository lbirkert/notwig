# Implementing an Extension

There is one rule to remember: **implement the trait you declared**. No second
attribute is needed.

```rust
use crate::contract::{Greeter, GreeterDispatch};

pub struct Hello;

impl Greeter for Hello {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}!"))
    }
}
```

Comparing with older versions of Teilbar: you no longer write
`#[teilbar_ext_impl(Greeter)]` on an inherent impl. The trait attribute
generates the dispatch wrapper, the wire types, and the handle. Everything that
is yours stays as normal Rust.

## What the generated handle gives you

For each trait, Teilbar creates a handle type. It has one method per trait
method, with the context argument removed:

```rust
let greeter = cx.extension(EP_GREETER);
let text = greeter.greet("Ada".into()).await?;
```

The handle is cheap to clone and can be passed around. Calling it schedules work
through the host; you never construct requests yourself.

## Calling another extension from an implementation

Declare the context in the contract, then use it in the implementation:

```rust
#[teilbar_ext_trait]
pub trait Summary {
    async fn render(&self, cx: &Cx) -> Result<String, ExtensionError>;
}

impl Summary for MySummary {
    async fn render(&self, cx: &Cx) -> Result<String, ExtensionError> {
        let mut out = String::new();
        for greeter in cx.extensions(EP_GREETER)? {
            out.push_str(&greeter.greet("Ada".into()).await?);
        }
        Ok(out)
    }
}
```

Calls are cooperative and run on the host's scheduler. There is no spawning,
no cancellation, and no timer API in Teilbar itself; an extension asks the host
for work by calling a point.

## Errors

Return `ExtensionError::new("message")` for recoverable failures. The error is
serialized back to the caller as a typed error, so one broken extension does not
take down the frame.
