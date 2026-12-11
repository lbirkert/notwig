//! Settings window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the settings window.
#[teilbar_ext_trait]
pub trait Settings {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the settings window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Settings, count = 1)]
pub struct SettingsEp;

/// Default host implementation of the settings window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreSettings;

impl Settings for CoreSettings {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::chrome::chrome_drawers::SettingsDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the settings window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SettingsEp);
    pack.adds(SettingsEp, || CoreSettings);
}

pub(crate) mod audio;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsCategory {
    Shortcuts,
    Extensions,
    #[default]
    Audio,
}
