# Basics

Teilbar extensions communicate through ordinary synchronous Rust traits. An
extension point defines a slot, a pack registers implementations, and callers
retrieve a borrowed trait reference and call methods directly.

For the background on why Teilbar uses in-process calls instead of an RPC or
WebAssembly boundary, see [Direct In-Process Calls](in-process.md).

## Extension traits and points

Define a contract trait with `#[teilbar_ext_trait]`. Methods are synchronous,
take `&self`, optionally take `&ExtensionContext` as the first argument after
`&self`, and return `Result<T, ExtensionError>`.

```rust
use teilbar::prelude::*;
use teilbar_ext::{ExtensionError, ExtensionPackConfig};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "demo",
    name: "Demo",
    author: "Demo",
};

#[teilbar_ext_trait]
pub trait Command {
    fn name(&self) -> Result<String, ExtensionError>;
    fn execute(&self, cx: &ExtensionContext) -> Result<(), ExtensionError>;
}
```

Declare one extension point for the trait:

```rust
#[teilbar_ext_point(PACK, Command, count = 1..)]
pub struct CommandEp;
```

The point id is derived from the pack id and the point type name. `count`
accepts an exact value such as `1`, an upper bound such as `..=4`, or a range
such as `1..`.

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
        // cx.extension(ClipboardEp).write(cx, "copied".into())?;
        Ok(())
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.defines(CommandEp);
    pack.adds(CommandEp, || std::sync::Arc::new(CopyCommand));
}
```

Add `PACK` to whatever module/type-level const your crate uses; the point and
pack macros read its `ExtensionPackConfig`.

## Calling extensions

`cx.extension(Point)` returns a borrow guard that dereferences to the
registered trait implementation. Methods call it synchronously, and traits
that take `cx` receive it explicitly at the call site:

```rust
let command = cx.extension(CommandEp);
let name = command.name()?;
command.execute(cx)?;
```

For open-ended families, define an extension key:

```rust
#[teilbar_ext_key(Command)]
pub struct CommandKey<'a>(&'a str);

pub fn build(pack: &mut ExtensionPack) {
    pack.adds(CommandKey("demo.copy"), || std::sync::Arc::new(CopyCommand));
}

let copy = cx.extension(CommandKey("demo.copy"));
let all = cx.extensions(CommandKey(""));
for command in all.iter() {
    let _ = command.name()?;
}
```

## Shared state

Packs can declare host-owned shared state, and extensions access it through
`cx.state::<T>()`. See [Shared State](shared-state.md) for details.
