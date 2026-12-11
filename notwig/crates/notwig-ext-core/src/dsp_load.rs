//! Dsp load window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the DSP load window.
#[teilbar_ext_trait]
pub trait DspLoad {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the DSP load window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DspLoad, count = 1)]
pub struct DspLoadEp;

/// Default host implementation of the DSP load window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDspLoad;

impl DspLoad for CoreDspLoad {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::chrome::chrome_drawers::DspLoadDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the DSP load window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DspLoadEp);
    pack.adds(DspLoadEp, || CoreDspLoad);
}
