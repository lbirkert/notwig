//! Recovery dialog extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the recovery dialog.
#[teilbar_ext_trait]
pub trait Recovery {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the recovery dialog. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Recovery, count = 1)]
pub struct RecoveryEp;

/// Default host implementation of the recovery dialog.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreRecovery;

impl Recovery for CoreRecovery {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let runtime = cx.extension(crate::AppRuntimeEp).get().await?;
        let ui_state = cx.extension(crate::AppUiStateEp).get().await?;
        let mut state = crate::state::AppStateData::with_ui_runtime(ui_state, runtime);
        crate::app::recovery_window(&mut ui, &mut state);
        cx.extension(crate::AppUiStateEp).set(state.ui).await?;
        Ok(ui)
    }
}

/// Registers the recovery dialog point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(RecoveryEp);
    pack.adds(RecoveryEp, || CoreRecovery);
}
