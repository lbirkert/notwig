# What is a Pack?

A pack is the unit you ship and install. It is a ZIP containing a `pack.json`
manifest, one or more target binaries, an icon, and any declared assets. When a
host installs a pack, its extensions become available on the points they target.

## Declarations live in one function

```rust
use teilbar_ext::{ExtensionPackBuilder, teilbar_ext_pack};

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_GREETER);
    pack.replace(EP_STATUS);
    pack.add(EP_GREETER, || Hello);
    pack.add(EP_STATUS, || VersionStatus);
    pack.on_unload(|| {
        // release pack-owned resources
    });
}
```

The function runs once. Teilbar records its declarations and replays them when
the host loads the pack: definitions before registrations, factories when the
load phase runs, and cleanup callbacks on unload.

You do not need to know how that replay works. Write `build`, declare what the
pack contributes, and let the runtime handle the phases.

## `pack.json`

`pack.json` is the author-facing configuration. A scaffolded pack starts with:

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

Identity fields (`id`, `name`, `version`, `image`, and so on) are yours. The
`targets` field tells the CLI which entrypoints to package; it is not needed at
runtime. Points, additions, claims, and dependencies are not written here —
they come from the pack's registration data when it is activated.

## Targets

A pack can ship a WASM binary, a native library, or both. The host picks the
first entrypoint it supports, in manifest order. Building a pack for one target
is a normal workflow: set `targets` in `pack.json` and build only that
entrypoint.

## Installing

`cargo teilbar` installs nothing; it produces a ZIP. The host installs it:

```rust
use std::path::Path;
use teilbar::{ExtensionHost, HostConfig, install_pack_zip_file};

install_pack_zip_file(root, Path::new("hello.zip"), None)?;
let host = ExtensionHost::load(root, &HostConfig::default())?;
```

`host.infos()` then reports one entry per discovered pack, including load
failures, so a broken pack does not stop the application.
