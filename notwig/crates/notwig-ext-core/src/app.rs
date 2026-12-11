//! Root application shell extension definition.

use crate::PACK;
use crate::shell::regions::ShellRegion;
use teilbar::prelude::*;

/// Draws the app shell through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait App {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the app shell.
#[teilbar_ext_point(PACK, App, count = 1)]
pub struct AppEp;

/// The single root extension. It composes the whole application by calling
/// every other extension point recursively; no host crate performs layout.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreApp;

impl App for CoreApp {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::draw_with_core_state(ui, |state, ui| {
            Ok(crate::shell::views::shell::draw_shell(cx, state, ui))
        })
    }
}

/// Registers the app shell point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.adds(AppEp, || CoreApp);
}
