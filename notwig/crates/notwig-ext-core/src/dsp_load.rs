//! Dsp load window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the DSP load window.
#[teilbar_ext::teilbar_ext_trait]
pub trait DspLoad {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the DSP load window. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, DspLoad, id = "notwig.dsp_load", count = 0..=1)]
pub struct DspLoadEp;

/// Registers the DSP load window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DspLoadEp);
}
