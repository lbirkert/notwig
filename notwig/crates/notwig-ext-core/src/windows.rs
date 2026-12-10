//! Modal windows extension definition.

use ::teilbar_ext::ExtensionPack;

/// Draws the modal windows and dialogs.
#[::teilbar_ext::teilbar_ext_trait]
pub trait Windows {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the modal windows. Exactly one implementation is active.
#[::teilbar_ext::teilbar_ext_point(PACK, Windows, id = "notwig.windows", count = 1)]
pub struct WindowsEp;

/// Default windows implementation, delegating to the host drawer.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreWindows;

impl Windows for CoreWindows {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        let drawer = cx
            .state::<crate::PaneDrawers>()
            .and_then(|drawers| drawers.windows.clone());
        ::core::future::ready(()).await;
        Ok(match drawer {
            Some(drawer) => {
                drawer.draw(&mut ui);
                ui
            }
            None => ui,
        })
    }
}

/// Registers the windows point and its default implementation.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(WindowsEp);
    pack.adds(WindowsEp, || CoreWindows);
}
