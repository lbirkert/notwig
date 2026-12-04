# Authoring extensions

## Create a package

```sh
cargo teilbar new my-extension
```

The scaffold is a normal library crate plus:

```text
extension.json
icon.png
src/lib.rs
```

## Manifest

```json
{
  "id": "com.example.my-extension",
  "name": "My Extension",
  "vendor": "Example",
  "version": "0.1.0",
  "api_version": 0,
  "capabilities": [],
  "description": "An example Teilbar extension."
}
```

Source manifests may omit `entrypoints`; `cargo teilbar build --package` adds
the selected target entrypoint.

## Entrypoints

```rust
use teilbar_ext::{ExtensionBuilder, PreloadBuilder, teilbar_ext};

#[teilbar_ext(preload)]
pub fn preload(extension: &mut PreloadBuilder) {
    // extension.register_extension_point(MY_POINT);
}

#[teilbar_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    // extension.register_extension(MY_POINT, MyImplementation)?;
}

#[teilbar_ext(unload)]
pub fn unload(_context: &mut teilbar_ext::UnloadContext) {}
```

`load` is required. `preload` is required when the package declares points.
`unload` is optional.

## Implement a host contract

The host defines the trait. The package depends on the defining contract crate:

```rust
use teilbar_ext::{Cx, ExtensionError};

pub struct MyGreeter;

#[teilbar_ext::teilbar_ext_impl(Greeter)]
impl MyGreeter {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok(format!("Hello, {name}"))
    }
}
```

The implementation is registered during `load`:

```rust
#[teilbar_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension
        .register_extension(EP_GREETER, MyGreeter)
        .expect("matching contract");
}
```

## UI

Return a `UiBuilder` for host-owned composition:

```rust
#[teilbar_ext::teilbar_ext_impl(Editor)]
impl MyEditor {
    async fn draw(&self, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        ui.label("Hello from an extension");
        Ok(ui)
    }
}
```

Guest-egui panels use the private egui context supplied by Teilbar and return a
validated frame. See [`04_ui_builder.md`](04_ui_builder.md).

## Build and package

```sh
cargo teilbar build --entrypoint wasm
cargo teilbar build --entrypoint linux-x86_64
cargo teilbar build --package --out-dir dist
```

The installed package is a ZIP with `extension.json`, the entrypoint artifact,
the icon, and any included assets.

## Limits

- WASM packages use a fixed 1 MiB bump heap for host inputs and guest outputs.
- Panel frames have bounded mesh, vertex, index, texture, action, event, text,
  and byte limits.
- Do not retain host pointers or the guest `egui::Context` across calls.
