use notwig_ext_api::{
    Cx, ExtensionError, UiHandle, UiSurfaceDescriptor, UiSurfaceExtension,
    UiSurfaceExtensionDispatcher, UiSurfaceExtensionRequest, UiSurfaceExtensionResponse,
    notwig_ext_impl,
};

#[derive(Default)]
struct ExampleSurface;

#[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
#[notwig_ext_impl(UiSurfaceExtension)]
impl ExampleSurface {
    async fn descriptor(&self) -> Result<UiSurfaceDescriptor, ExtensionError> {
        Ok(UiSurfaceDescriptor {
            id: "com.example.surface".into(),
            title: "Example Surface".into(),
            default_size: [200.0, 120.0],
            extension_id: None,
        })
    }

    async fn draw(&self, _cx: &Cx, ui: UiHandle) -> Result<(), ExtensionError> {
        let _ = ui;
        Ok(())
    }
}

#[test]
fn surface_impl_compiles_with_injected_cx() {
    let _ = ExampleSurface;
}
