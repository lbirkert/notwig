# Basics

If you read the previous chapter you should now have a glimpse of **why** we need a modular app extension framework like `teilbar`. Let's continue by taking a look at **how** teilbar works.

## Extension Points

Extensions need clearly defined places where they can contribute functionality.

Picture this: We are building a file explorer application that allows users to extend its functionality. Let's try to simply allow users to extend the application in any way they want. This might sound appealing but it quickly creates problems:

- Two extensions might allocate the same screen space making them unuseable together.
- The application gets inconsistent as many different extensions extend the application in arbitrary ways.
- Extension development becomes unnecessarily difficult as there is no reuseable way of doing things.

Teilbar addresses this issue through **Extension Points**. An extension point is a place where functionality can be contributed. It defines what methods need to be implemented and how many implementations can be registered.

Let's look at an example. We want users to be able to add their own commands to our application, so we firstly define the trait that every command must implement. This is namely a getter for the commands name and a method for executing the command.

```rust
pub trait Command {
    fn name(&self) -> String;
    fn execute(&self);
}
```

To make this trait work with teilbar we have to add a macro and make our methods asynchronous. This is required for teilbars task scheduler to work correctly. You can however write normal synchronous code in asynchronous methods, so this is not a limitation.

```rust
#[teilbar_ext_trait]
pub trait Command {
    async fn name(&self) -> String;
    async fn execute(&self);
}
```

With the contract defined, let's declare an extension point that accepts multiple command implementations:

```rust
pub struct CommandEp;
```

We have to add another macro to tell teilbar which contract this extension point uses. In this example, `demo.commands` is called an extension identifier that helps us debugging dependency conflicts.

```rust
#[teilbar_ext_point(Command, "demo.command")]
pub struct CommandEp;
```
```
```

## Extensions

Now that we have a place for commands, we also need to implement some. In teilbar implementations of an Extension Trait are called **Extensions**.

Let's start with two fairly common commands: copy and paste. For now, let's skip their implementation:

```rust
pub struct CopyCommand;

impl Command for CopyCommand {
    async fn name(&self) -> String { "copy".to_string() }
    async fn execute(&self) { todo!() }
}

pub struct PasteCommand;

impl Command for PasteCommand {
    async fn name(&self) -> String { "paste".to_string() }
    async fn execute(&self) { todo!() }
}
```

## Extension Packs

Let's quickly register our extensions. In teilbar, extensions and extension points are bundled together in an **Extension Pack**. For this, add a method like the following:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPack) {
    pack.define(CommandEp);
    pack.add(CommandEp, || CopyCommand);
    pack.add(CommandEp, || PasteCommand);
}
```

Let's quickly break this down:
- `#[teilbar_ext_pack]` tells teilbar to call the following method for loading the extension.
- `pack: &mut ExtensionPack` is the registration handle we use for adding extension points and extensions.
- `pack.define(CommandEp)` this defines the command extension point. This is required for dependency tracking.
- `pack.add(CommandEp, || CopyCommand)` this adds a command extension to the command extension point.

## Calling Extensions

Let's now implement the copy and paste commands. They clearly need a way of interacting with the system clipboard. We could implement clipboard handling directly inside both commands, but that would duplicate functionality and tie the commands to a particular clipboard implementation. If we want to replace the clipboard implementation, we have to replace our commands as well.

There is a better way of doing this: We can define another extension trait for clipboard functionality:

```rust
#[notwig_ext_trait]
pub trait Clipboard {
    async fn read() -> String;
    async fn write(msg: String);
}
```

We can then declare an extension point like before:

```rust
#[teilbar_ext_point(Clipboard, "demo.clipboard", count=1)]
pub struct ClipboardEp;
```

The `count=1` parameter is new. It tells teilbar that this extension point must have exactly one implementation. If there are multiple extensions or none, the extension loader will yield an error. This parameter actually accepts a range, so let's quickly limit our commands to a maximum of 4.

```rust
#[teilbar_ext_point(Command, "demo.command", count=..=4)]
pub struct CommandEp;
```

We can now provide a system clipboard extension. Let's also omit the implementation for now.

```rust
pub struct SystemClipboard;

impl Clipboard for SystemClipboard {
    async fn read(&self) -> String { todo!() }
    async fn write(&self, text: String) { todo!() }
}
```

Let's also register it in the build method:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPack) {
    pack.require(ClipboardEp);
    pack.clears(CommandEp);
    
    pack.define(CommandEp);
    pack.add(CommandEp, || CopyCommand);
    pack.add(CommandEp, || PasteCommand);

    pack.define(ClipboardEp);
    pack.add(ClipboardEp, || SystemClipboard);
}
```

With the clipboard extension in place, we now need a way of retrieving the clipboard extension. This requires our method signature to change a little:

```rust
#[teilbar_ext_trait]
pub trait Command {
    async fn name(&self) -> String;
    async fn execute(&self, cx: &ExtensionContext);
}
```

There is a new argument: `cx: &ExtensionContext`. Let's use this to retrieve and call the clipboard extension for our Paste Command:

```rust
impl Command for PasteCommand {
    // ...

    async fn execute(cx: &ExtensionContext) {
        // retrieve the registered extension
        let clipboard = cx.extension(ClipboardEp);
        
        // read the clipboard
        let contents = clipboard.read().await;

        // ...
    }
}
```

 `cx.extension()` actually returns an extension handle instead of an extension directly. This causes us to not have to pass the extension context when calling another extension. Internally executing a remote extension function requires us to pause current execution to allow the runtime to call the other extension. The `.await` does this for us.

Note that also all methods that may call another extension need an extension context.
It is therefore a good idea to always declare methods in your extension traits in this manner.

Let's quickly also update the Copy Command:

```rust
impl Command for CopyCommand {
    // ...

    async fn execute(&self, cx: &ExtensionContext) {
        // retrieve the registered extension
        let clipboard = cx.extension(ClipboardEp);

        // write to the clipboard
        clipboard.write(/* ... */).await;
    }
}
```

Now, neither command depends on `SystemClipboard` directly. They only depend on the clipboard extension point. The runtime takes care of finding the registered implementation and dispatching the calls.

## Hosting Extensions

// TODO: this is shit

The **Extension Runtime** brings extension points, extensions, and extension packs together.

It discovers installed packs, reads their manifests, validates their contracts and dependencies, and loads a binary compatible with the host's execution environment. It then registers the available implementations and provides typed handles through which extensions can communicate.

For example, the application can retrieve all registered commands and invoke them:

```rust
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);

for command in cx.extensions::<CommandKey<'_>>()? {
    command.execute().await;
}
```

Communication is handled according to where the participating extensions execute. When both implementations are available within the same runtime environment, calls can be dispatched directly. When a call crosses an execution boundary, the host scheduler handles the communication.

This is particularly important for supporting both native and WebAssembly extensions. They do not need to share memory or exchange Rust objects directly to communicate through their declared interfaces.

The runtime also coordinates UI composition. Extensions provide their contributions through defined interfaces, and the host collects these contributions and renders them as part of the application. This allows the host to maintain a consistent interface without requiring extensions to share the underlying UI framework or its rendering context.

## Building Extension Packs

Individual extensions need to be distributed, installed, and managed.

// TODO: manually package first, then use cargo teilbar for packaging

An extension pack is a ZIP archive containing a `pack.json` manifest and one or more binaries for its supported execution targets. Besides providing the actual implementations, a pack declares which extension points it introduces, which existing points it contributes to, and which implementations it intends to replace. Dependencies on other packs can also be specified.

## Replacing Extensions

Let's return to our clipboard example. After releasing the application, users start reporting that copying and pasting does not work correctly on Windows. The problem turns out to be a bug in our clipboard implementation.

Normally, this would mean fixing the implementation, releasing a new application version, and hoping everyone actually installs the update. Meanwhile, users are getting increasingly frustrated, and someone has probably already vibe-coded a replacement file manager over the weekend.

With Teilbar, we have another option: publish a replacement clipboard extension.

A separate pack can provide a corrected implementation and declare that it replaces the existing implementation at `EP_CLIPBOARD`:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.replace(EP_CLIPBOARD, || FixedWindowsClipboard);
}
```

The replacement implements the same clipboard contract as the original. Consequently, the copy and paste commands do not need to change at all. They continue calling `EP_CLIPBOARD`, but the runtime now dispatches those calls to the replacement implementation.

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
