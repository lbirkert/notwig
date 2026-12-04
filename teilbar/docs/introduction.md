# Introduction

The previous chapter discussed why extension-based applications are becoming increasingly relevant and why building them in Rust is more difficult than it might initially seem. This chapter introduces the concepts behind Teilbar and explains how they fit together.

## Extension Points

Imagine building a file manager that allows users to extend its functionality. One extension adds a preview panel, another introduces a terminal, and a third adds a custom file browser. If every extension could decide for itself where and how its functionality appears, the application would quickly become difficult to use. Extensions might compete for the same screen space, introduce conflicting interaction patterns, or implement their own ideas of how the application should look and behave.

Giving extensions unlimited freedom would also make extension development unnecessarily difficult. Every author would have to understand the application's internal structure and make assumptions about how their extension interacts with the rest of the interface.

Instead, the application should define where extensions can contribute functionality and what is expected of them. In Teilbar, these locations are called **Extension Points (EPs)**.

An extension point describes a specific integration location within an application. It has a unique identifier, a contract defining the functionality expected from implementations, and a cardinality determining how many implementations it accepts.

For example, a file manager could define an extension point for displaying status information:

```rust
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");
```

The `typed_many` constructor indicates that multiple implementations can be registered at this point. A single-instance extension point can be used when only one implementation is allowed.

The contract is defined through a Rust trait. This gives extension authors a clearly defined interface to implement and allows Teilbar to validate compatibility when loading an extension pack. Extension point identifiers are namespaced, such as `demo.status`, to avoid collisions between independently developed packs.

## Extensions

Now that applications can define where functionality can be contributed, we need a way to actually provide that functionality. In Teilbar, an implementation registered at an extension point is called an **Extension**.

An extension implements the trait associated with its extension point. The `#[teilbar_ext_trait]` attribute generates the additional communication and dispatch machinery required by Teilbar, allowing authors to work with ordinary Rust traits and async methods.

For example, an extension providing version information could look like this:

```rust
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}
```

The implementation does not need to know how it will be loaded or which application will use it. It only needs to satisfy the contract of its extension point.

Once registered and activated by the host, an implementation becomes an **Extension Instance**. This distinction is useful because an implementation describes the code, whereas an instance refers to an implementation that is actually available within a running application.

## Extension Packs

Individual extensions still need to be distributed, installed, and managed. For this purpose, Teilbar groups extensions into **Extension Packs**.

An extension pack is a ZIP archive containing a `pack.json` manifest and one or more binaries for its supported execution targets. Besides providing the actual implementations, a pack declares which extension points it introduces, which existing points it contributes to, and which implementations it intends to replace. Dependencies on other packs can also be specified.

These contributions are described through a single build function:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_STATUS);
    pack.add(EP_STATUS, || VersionStatus);
}
```

Here, `define` declares an extension point owned by the pack, while `add` registers an implementation at an extension point. The `replace` operation can be used when a pack intends to replace existing implementations.

Keeping these declarations together gives Teilbar a complete description of what an extension pack contributes without requiring the runtime to inspect the implementation details.

## The Runtime

Finally, we need something that brings the extension points, extensions, and extension packs together. This is the responsibility of the **Extension Runtime**.

The runtime discovers installed packs, reads their manifests, validates their contracts and dependencies, and loads a binary compatible with the host's execution environment. It then registers the available implementations and provides typed handles through which extensions can communicate.

For example, an extension can retrieve all implementations registered at a particular extension point and invoke their methods:

```rust
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);
for status in cx.extensions(EP_STATUS)? {
    println!("{}", block_on(status.text())?);
}
```

Communication is handled according to where the participating extensions execute. When both implementations are available within the same runtime environment, calls can be dispatched directly. When a call crosses an execution boundary, the host scheduler handles the communication.

This is particularly important for supporting both native and WebAssembly extensions. They do not need to share memory or exchange Rust objects directly to communicate through their declared interfaces.

The runtime also coordinates UI composition. Extensions provide their contributions through defined interfaces, and the host collects these contributions and renders them as part of the application. This allows the host to maintain a consistent interface without requiring extensions to share the underlying UI framework or its rendering context.

## Putting It Together

The four concepts form the foundation of Teilbar:

- **Extension Points** define where and under which contracts functionality can be contributed.
- **Extensions** implement these contracts and provide the actual functionality.
- **Extension Packs** distribute extensions and describe their contributions and dependencies.
- **The Runtime** loads the packs, registers their implementations, and handles communication between them.

Teilbar deliberately leaves application-specific concerns such as document models, commands, and settings to the application developer. Its responsibility is to provide the infrastructure that makes independently developed extensions work together across different execution environments.

The following chapters examine these concepts and their implementation in more detail.
