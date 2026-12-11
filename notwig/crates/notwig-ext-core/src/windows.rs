//! Modal windows extension definition.

use crate::PACK;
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
#[::teilbar_ext::teilbar_ext_point(PACK, Windows, count = 1)]
pub struct WindowsEp;

/// Registers the windows point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(WindowsEp);
}
