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
        let mut app_data = cx.extension(crate::AppStateEp).get().await?;
        let host = cx
            .state::<crate::HostUiContext>()
            .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
        let result = host
            .with_frame(|frame| -> Result<_, crate::ExtensionError> {
                let mut state = crate::state::CoreUiState {
                    ui: &mut app_data,
                    doc: &frame.doc,
                    runtime: &frame.runtime,
                    ctx: &frame.ctx,
                };
                crate::app::recovery_window(&mut ui, &mut state);
                Ok(ui)
            })
            .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??;
        cx.extension(crate::AppStateEp).set(app_data).await?;
        Ok(result)
    }
}

/// Registers the recovery dialog point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(RecoveryEp);
    pack.adds(RecoveryEp, || CoreRecovery);
}
