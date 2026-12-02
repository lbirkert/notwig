use notwig_ext_api::{
    AppExtension, AppExtensionDispatcher, AppExtensionRequest, AppExtensionResponse, Cx,
    ExtensionError, UiBuilder, notwig_ext_impl,
};

#[derive(Default)]
struct TestApp;

#[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
#[notwig_ext_impl(AppExtension)]
impl TestApp {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        Ok(ui)
    }
}

#[test]
fn app_extension_impl_compiles() {
    let _ = TestApp;
}
