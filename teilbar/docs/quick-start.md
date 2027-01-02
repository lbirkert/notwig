# Basics

Teilbar extensions communicate through ordinary synchronous Rust traits. An
extension point defines a slot, a pack registers implementations, and callers
retrieve a borrowed trait reference and call methods directly.

For the background on why Teilbar uses in-process calls instead of an RPC or
WebAssembly boundary, see [Direct In-Process Calls](in-process.md).

## Extension traits and keys

Define a contract trait as a plain Rust trait — no attribute is needed. Methods
are synchronous, take `&self`, optionally take `&ExtensionContext` as the first
argument after `&self`, and return `Result<T, ExtensionError>`. Every extension
trait is accompanied by an extension key.

```rust
use teilbar::prelude::*;
use teilbar_ext::{ExtensionError, ExtensionPackConfig};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "demo",
    name: "Demo",
    author: "Demo",
};

pub trait Command {
    fn name(&self) -> Result<String, ExtensionError>;
    fn execute(&self, cx: &ExtensionContext) -> Result<(), ExtensionError>;
}
```

Declare one extension key for the trait. For an open-ended family use a tuple
key wrapping `&str`:

```rust
#[teilbar_ext_key(Command)]
pub struct CommandKey<'a>(&'a str);
```

For a singleton trait use a unit key:

```rust
#[teilbar_ext_key(Command)]
pub struct CommandKey;
```

A fixed point is still available as `#[teilbar_ext_point(PACK, Trait, count = …)]`
on a unit struct; prefer keys for new contracts.

## Implementations and packs

Implement the trait on ordinary Rust types. A pack declares its points and
registers implementations as `Arc<dyn Trait>` values:

```rust
pub struct CopyCommand;

impl Command for CopyCommand {
    fn name(&self) -> Result<String, ExtensionError> {
        Ok("copy".to_owned())
    }

    fn execute(&self, cx: &ExtensionContext) -> Result<(), ExtensionError> {
        // Call another extension directly.
        // cx.extension(ClipboardKey).write(cx, "copied".into())?;
        Ok(())
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.adds(CommandKey("demo.copy"), || std::sync::Arc::new(CopyCommand));
}
```

Add `PACK` to whatever module/type-level const your crate uses; the point and
pack macros read its `ExtensionPackConfig`.

## Calling extensions

`cx.extension(Key)` returns a borrow guard that dereferences to the registered
trait implementation (a unit key resolves its singleton). Methods call it
synchronously, and traits that take `cx` receive it explicitly at the call
site:

```rust
let command = cx.extension(CommandKey("demo.copy"));
let name = command.name()?;
command.execute(cx)?;
```

List every implementation in a key family:

```rust
let all = cx.extensions(CommandKey(""));
for command in all.iter() {
    let _ = command.name()?;
}
```

## Shared state

Packs can declare host-owned shared state, and extensions access it through
`cx.state::<T>()`. See [Shared State](shared-state.md) for details.
