# What is a Pack?

So far we have been wiring pieces together inside one program. That is fine while you are building, but at some point you want to hand someone a file they can install. That file is an extension pack.

A pack is a ZIP with a `pack.json` manifest, one or more target binaries, an icon, and any assets the author declared. When a host installs it, its extensions become available on the points they target. From the host's point of view, installing a pack is how new behaviour arrives without rebuilding the application.

## The build function

Everything a pack contributes is declared in one function. I name it `build` and give it a `pack` argument:

```rust
use teilbar_ext::{ExtensionPackBuilder, teilbar_ext_pack};

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_GREETER);
    pack.replace(EP_STATUS);
    pack.add(EP_GREETER, || Hello);
    pack.add(EP_STATUS, || VersionStatus);
    pack.on_unload(|| {
        // release anything the pack owns
    });
}
```

I like that this reads like a list of decisions. Define what you own. Claim what you replace. Add what you contribute. Say what to clean up.

The function runs once. Teilbar records the declarations, replays the definitions before the registrations, runs the factories when the pack is loaded, and calls the cleanup callbacks on unload. You don't have to write three lifecycle functions any more, and you don't need to know that three ABI exports exist underneath.

## The manifest

`pack.json` holds the human-facing details. When you scaffold a pack, you get something like this:

```json
{
  "manifest_version": 1,
  "id": "com.example.hello",
  "name": "Hello",
  "vendor": "Example",
  "version": "0.1.0",
  "api_version": 0,
  "targets": ["wasm", "native"],
  "capabilities": [],
  "description": "A new Teilbar extension.",
  "image": "icon.png"
}
```

The identity fields are yours to edit. `targets` tells the CLI which entrypoints to package; the host does not need it at runtime. You will notice that points, additions, and dependencies are *not* in this file. They come from the pack's registration data when the host activates it, which means there is only one place to look for what the pack actually does.

## Targets

A pack can ship a WASM binary, a native library, or both. The host walks the entrypoints in manifest order and takes the first one it can run. If you only want to publish a WASM version, set `targets` to just `["wasm"]` and build that entrypoint. I use that when I want a small, sandboxed release with no native code to trust.

## Installing

The CLI makes a ZIP. The host decides where it goes:

```rust
use std::path::Path;
use teilbar::{ExtensionHost, HostConfig, install_pack_zip_file};

install_pack_zip_file(root, Path::new("hello.zip"), None)?;
let host = ExtensionHost::load(root, &HostConfig::default())?;
```

After that, `host.infos()` tells you what was found. A pack that fails to load gets an entry with an error, so one bad download does not stop your application from starting. I consider that a requirement, not a nicety.
