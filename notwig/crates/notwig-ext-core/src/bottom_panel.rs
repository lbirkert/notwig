//! Bottom panel extension definition.

use crate::PACK;
use crate::extensions::{BottomPanelContext, BottomPanelDescriptor, BottomPanelFrame};
use teilbar::prelude::*;

/// Extension-drawn bottom panel with a validated panel frame.
#[teilbar_ext_trait]
pub trait BottomPanel {
    async fn descriptor(
        &self,
        cx: &ExtensionContext,
    ) -> Result<BottomPanelDescriptor, ExtensionError>;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: BottomPanelContext,
    ) -> Result<BottomPanelFrame, ExtensionError>;
}

/// Stable host point id for bottom panels.
#[teilbar_ext_point(PACK, BottomPanel, count = 0..)]
pub struct BottomPanelEp;

/// Registers the bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(BottomPanelEp);
}
