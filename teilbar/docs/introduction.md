# Introduction

The previous chapter discussed why extension-based applications are becoming increasingly relevant and why building them in Rust is more difficult than it might initially seem. This chapter introduces the concepts behind Teilbar and explains how they fit together.

## Extension Points

Extensions need clearly defined places where they can contribute functionality. Allowing them to modify an application wherever they want might sound appealing, but it quickly creates problems. Different extensions could introduce conflicting interfaces, compete for the same resources, or make assumptions about application internals. It would also make extension development unnecessarily difficult, as authors would have to understand large parts of the application just to add a relatively small feature.

Teilbar addresses this through **Extension Points (EPs)**. An extension point defines where functionality can be contributed, a contract describing what an implementation must provide, and a cardinality determining how many implementations can be registered.

Let's consider a simple command system. We want users to be able to add their own commands to an application, so we first need to define the contract that every command must implement:

```rust
#[teilbar_ext_trait]
pub trait Command {
    async fn execute(cx: &ExtensionContext) -> Result<(), ExtensionError>;
}
```

The `#[teilbar_ext_trait]` attribute generates the communication and dispatch machinery required by Teilbar. Extension authors can therefore define their interfaces using ordinary Rust traits and async methods.

With the contract defined, we can declare an extension point that accepts multiple command implementations:

```rust
#[teilbar_ext_point(Command, "demo.commands")]
pub struct CommandPoint;
```

Without a `count`, the point accepts any number of implementations. `count = 1` requires exactly one, while `count = 1..` allows one or more.

Extension point identifiers are namespaced, such as `demo.commands`, to avoid collisions between independently developed packs.

## Extensions

Now that we have a place for commands, we need to implement some. In Teilbar, implementations registered at extension points are called **Extensions**.

Let's start with two fairly common commands: copy and paste. For now, we will leave their implementations empty:

```rust
pub struct CopyCommand;

impl Command for CopyCommand {
    async fn execute(cx: &ExtensionContext) -> Result<(), ExtensionError> {
        todo!()
    }
}

pub struct PasteCommand;

impl Command for PasteCommand {
    async fn execute(cx: &ExtensionContext) -> Result<(), ExtensionError> {
        todo!()
    }
}
```

## Calling Extensions

Of course, copy and paste are not particularly useful without somewhere to put the copied data. We could implement clipboard handling directly inside both commands, but that would duplicate functionality and tie the commands to a particular clipboard implementation.

Instead, we can define another contract for clipboard functionality:

```rust
#[teilbar_ext_trait]
pub trait Clipboard {
    async fn read(cx: &ExtensionContext) -> Result<(), ExtensionError>;
    async fn write(cx: &ExtensionContext, ...) -> Result<(), ExtensionError>;
}
```

We can then declare an extension point for this contract:

```rust
#[teilbar_ext_point(Clipboard, "demo.clipboard", count = 1)]
pub struct ClipboardPoint;
```

Unlike our command extension point, this one accepts only a single implementation. We can now provide a system clipboard extension:

```rust
pub struct SystemClipboard;

impl Clipboard for SystemClipboard {
    async fn read(cx: &ExtensionContext) -> Result<(), ExtensionError> {
        // Read from the system clipboard
        todo!()
    }

    async fn write(cx: &ExtensionContext, ...) -> Result<(), ExtensionError> {
        // Write to the system clipboard
        todo!()
    }
}
```

With the clipboard extension point in place, we can implement our commands by retrieving its registered implementation through the extension context:

```rust
pub struct CopyCommand;

impl Command for CopyCommand {
    async fn execute(cx: &ExtensionContext) -> Result<(), ExtensionError> {
        let clipboard = cx.extension(ClipboardPoint);
        clipboard.write(cx, /* ... */).await?;
        Ok(())
    }
}

pub struct PasteCommand;

impl Command for PasteCommand {
    async fn execute(cx: &ExtensionContext) -> Result<(), ExtensionError> {
        let clipboard = cx.extension(ClipboardPoint);
        clipboard.read(cx).await?;
        Ok(())
    }
}
```

Neither command depends on `SystemClipboard` directly. They only depend on the clipboard extension point and its contract. The runtime takes care of finding the appropriate implementation and dispatching the calls.

## Extension Packs

Individual extensions need to be distributed, installed, and managed. For this purpose, Teilbar groups extensions into **Extension Packs**.

An extension pack is a ZIP archive containing a `pack.json` manifest and one or more binaries for its supported execution targets. Besides providing the actual implementations, a pack declares which extension points it introduces, which existing points it contributes to, and which implementations it intends to replace. Dependencies on other packs can also be specified.

These contributions are described through a single build function. We can put our clipboard implementation and both commands into one pack:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(CommandPoint);
    pack.define(ClipboardPoint);

    pack.add(ClipboardPoint, || SystemClipboard);
    pack.add(CommandPoint, || CopyCommand);
    pack.add(CommandPoint, || PasteCommand);
}
```

Here, `define` declares extension points owned by the pack, while `add` registers implementations at those points. The `replace` operation can be used when a pack intends to replace existing implementations.

## The Runtime

The **Extension Runtime** brings extension points, extensions, and extension packs together.

It discovers installed packs, reads their manifests, validates their contracts and dependencies, and loads a binary compatible with the host's execution environment. It then registers the available implementations and provides typed handles through which extensions can communicate.

For example, the application can retrieve all registered commands and invoke them:

```rust
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);

for command in cx.extensions(CommandPoint)? {
    command.execute(&cx).await?;
}
```

Communication is handled according to where the participating extensions execute. When both implementations are available within the same runtime environment, calls can be dispatched directly. When a call crosses an execution boundary, the host scheduler handles the communication.

This is particularly important for supporting both native and WebAssembly extensions. They do not need to share memory or exchange Rust objects directly to communicate through their declared interfaces.

The runtime also coordinates UI composition. Extensions provide their contributions through defined interfaces, and the host collects these contributions and renders them as part of the application. This allows the host to maintain a consistent interface without requiring extensions to share the underlying UI framework or its rendering context.

## Replacing Extensions

Let's return to our clipboard example. After releasing the application, users start reporting that copying and pasting does not work correctly on Windows. The problem turns out to be a bug in our clipboard implementation.

Normally, this would mean fixing the implementation, releasing a new application version, and hoping everyone actually installs the update. Meanwhile, users are getting increasingly frustrated, and someone has probably already vibe-coded a replacement file manager over the weekend.

With Teilbar, we have another option: publish a replacement clipboard extension.

A separate pack can provide a corrected implementation and declare that it replaces the existing implementation at `ClipboardPoint`:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.replace(ClipboardPoint, || FixedWindowsClipboard);
}
```

The replacement implements the same clipboard contract as the original. Consequently, the copy and paste commands do not need to change at all. They continue calling `ClipboardPoint`, but the runtime now dispatches those calls to the replacement implementation.

The original application does not need to be rebuilt or redistributed just to fix the clipboard implementation. Users can install the replacement pack independently, and other applications using the same extension contract can benefit from it as well.

Replacement is not limited to bug fixes. It can also be used to change implementations entirely, for example to provide an alternative backend, improve performance, or adapt functionality to a particular platform.

## Putting It Together

The four core concepts form the foundation of Teilbar:

- **Extension Points** define where and under which contracts functionality can be contributed.
- **Extensions** implement these contracts and provide the actual functionality.
- **Extension Packs** distribute extensions and describe their contributions, replacements, and dependencies.
- **The Runtime** loads the packs, registers their implementations, and handles communication between them.

Teilbar deliberately leaves application-specific concerns such as document models, commands, and settings to the application developer. Its responsibility is to provide the infrastructure that makes independently developed extensions work together across different execution environments.

The following chapters examine these concepts and their implementation in more detail.
