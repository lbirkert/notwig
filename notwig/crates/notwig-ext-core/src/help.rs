//! Help window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the help window.
#[teilbar_ext_trait]
pub trait Help {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the help window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Help, count = 1)]
pub struct HelpEp;

/// Default host implementation of the help window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreHelp;

impl Help for CoreHelp {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::chrome::chrome_drawers::HelpDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the help window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(HelpEp);
    pack.adds(HelpEp, || CoreHelp);
}
