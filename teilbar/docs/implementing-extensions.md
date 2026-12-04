# Implementing an Extension

Here is the part I like most. You implement the trait you wrote. Nothing else.

```rust
use crate::contract::{Greeter, GreeterDispatch};

pub struct Hello;

impl Greeter for Hello {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}!"))
    }
}
```

Older versions of Teilbar asked you to put a second attribute on an inherent impl block. I removed that. Once `#[teilbar_ext_trait]` is on the trait, the dispatch code, wire types, and handle are generated from it. Your implementation stays a normal `impl` block with a normal `async fn`.

If your implementation calls other extensions, the trait says so and the context arrives as a parameter. Here is a small one that asks every greeter on a point for its text:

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

Calls are cooperative. An extension does not spawn threads or start timers; it asks the host to run another extension and waits for the answer. The host owns that execution stack, which is why Teilbar can run the same code in a sandboxed WASM module or directly in your process without the extension knowing the difference.

When something goes wrong, return `ExtensionError`:

```rust
Err(ExtensionError::new("could not load the greeting template"))
```

It travels back as a typed error. One broken extension returns an error to its caller; it does not take the frame down with it.

I would not worry about the generated handle while you are learning. Use it like a normal async method on a value you got from `cx.extension(...)`. The machinery underneath is not part of the API you think about day to day.
