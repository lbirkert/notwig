# notwig-ext-macros

Proc-macro support for Notwig WASM and native extensions. The macros are
re-exported by `notwig-ext-api`; extension authors normally depend only on that
crate.

`#[notwig_ext(load)]` wraps the load-phase entrypoint and generates the main ABI:

```rust
use notwig_ext_api::{DeviceExtension, ExtensionBuilder, notwig_ext};

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension.register_device_extension(MyDevice::new());
}
```

Two optional phases run around it:

```rust
use notwig_ext_api::{ExtensionPoint, PreloadBuilder, UnloadContext, notwig_ext};

const MY_POINT: ExtensionPoint<dyn MyInterface> =
    ExtensionPoint::typed("com.example.my-point");

#[notwig_ext(preload)]
pub fn preload(extension: &mut PreloadBuilder) {
    extension.register_extension_point(MY_POINT);
}

#[notwig_ext(unload)]
pub fn unload(_context: &mut UnloadContext) {}
```

Preload declarations are collected before load registration. Unload runs when
the host drops the extension instance. The legacy `#[notwig_extension]`
attribute is an alias for `#[notwig_ext(load)]`.

## Interfaces

`#[notwig_ext_trait]` generates a typed interface:
`TraitHandle`, request/response enums, a dispatcher, and
`impl ExtensionTrait for dyn Trait` with `const HASH` and
`const ABI_VERSION`.

```rust
#[notwig_ext_trait]
pub trait Echo {
    async fn echo(&self, value: String) -> Result<String, notwig_ext_api::ExtensionError>;
}
```

Interface methods are `async`, take `&self` followed by their wire arguments,
have no generics/lifetimes, and return `Result<T, ExtensionError>`. The macro
lowers each one to an object-safe `Task`-returning method. Arguments and return
values are bitcode encoded. `HASH` is derived from the canonical method
signatures, so declaration order does not matter; `ABI_VERSION` is the current
SDK ABI.

## Implementations

Annotate an inherent impl block with `#[notwig_ext_impl(Trait)]`. The macro
generates `ExtensionInstance<dyn Trait>` and the dispatch/erasure glue:

```rust
#[notwig_ext_impl(Echo)]
impl MyEcho {
    async fn echo(
        &self,
        cx: &notwig_ext_api::Cx,
        value: String,
    ) -> Result<String, notwig_ext_api::ExtensionError> {
        Ok(value)
    }
}

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension
        .register_extension(ECHO_POINT, MyEcho)
        .expect("matching trait id");
}
```

The data form may inject `&Cx` after `&self`; it is not part of the wire request.
The UI form is recognized for bottom panels and audio sub-editors and owns the
guest egui context. UI trait methods are async too, but authors still write the
egui draw body on the inherent impl; the generated adapter runs the frame
synchronously and returns a ready task:

```rust
#[notwig_ext_impl(notwig_ext_api::BottomPanelExtension)]
impl NotesPanel {
    fn descriptor(&self) -> notwig_ext_api::BottomPanelDescriptor { ... }

    fn draw(
        &mut self,
        ui: &mut notwig_ext_api::egui::Ui,
        context: &notwig_ext_api::BottomPanelContext,
    ) -> notwig_ext_api::BottomPanelResponse { ... }
}
```

The generated UI object holds `Mutex<Self>` and `Mutex<egui::Context>`, runs
`panel_frame::run_frame`, converts the response to the point frame, validates it,
and encodes the typed response. Authors never manage the guest egui context.

## Generated ABI

On `wasm32-unknown-unknown` the load macro generates `notwig_abi_version`,
`notwig_ext_preload`, `notwig_ext_load`, `notwig_ext_unload`,
`notwig_ext_registrations`, `notwig_ext_update_assets`, `notwig_alloc`,
`notwig_free`, the `notwig_device_*` family, and `notwig_ext_invoke`. Native
targets generate the same version, lifecycle, asset, device, and invoke symbols
with pointer-sized arguments and direct host pointers. `notwig_audio_sub_editor_*`,
`notwig_bottom_panel_*`, and `notwig_command_execute` are legacy ABI names kept
only for older packages; new UI and command implementations use
`notwig_ext_invoke`.

Each compiled module may contain at most one function per phase and exactly one
`#[notwig_ext(load)]` entrypoint.
