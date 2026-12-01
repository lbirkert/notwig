use notwig_ext_api::{
    Cx, ExtensionError, UiContext, UiHandle, UiSurfaceDescriptor, UiSurfaceExtension,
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

    async fn draw(&self, _cx: &Cx, context: UiContext, ui: UiHandle) -> Result<(), ExtensionError> {
        let _ = (context, ui);
        Ok(())
    }
}

#[test]
fn surface_impl_compiles_with_injected_cx_and_context() {
    let _ = ExampleSurface;
}

#[test]
fn descriptor_rejects_invalid_extension_id() {
    let descriptor = UiSurfaceDescriptor {
        id: "surface".into(),
        title: "Surface".into(),
        default_size: [100.0, 80.0],
        extension_id: Some(String::new()),
    };
    assert!(descriptor.validate().is_err());
}
