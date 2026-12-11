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
pub struct CoreShell;

/// Backwards-compatible name for the root extension.
pub type CoreApp = CoreShell;

impl App for CoreShell {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        ::core::future::ready(()).await;
        let _ = cx;
        crate::draw_with_core_state(ui, |state, ui| {
            let shell = crate::shell::views::shell::BuilderShellRegion::with_regions(
                std::sync::Arc::new(crate::shell::views::info::region::BuilderSidebarRegion),
                std::sync::Arc::new(
                    crate::shell::views::arranger::region::BuilderArrangerRegion::default(),
                ),
                std::sync::Arc::new(
                    crate::shell::views::audio_editor::region::BuilderAudioEditorRegion,
                ),
                std::sync::Arc::new(
                    crate::shell::views::midi_editor::region::BuilderMidiEditorRegion::default(),
                ),
                std::sync::Arc::new(
                    crate::shell::views::device_editor::region::BuilderDeviceEditorRegion,
                ),
                std::sync::Arc::new(
                    crate::shell::views::automation::region::BuilderAutomationEditorRegion,
                ),
            )
            .with_panes(
                std::sync::Arc::new(crate::shell::views::shell::CoreAppBar),
                std::sync::Arc::new(crate::shell::views::shell::CoreTopBar),
                std::sync::Arc::new(crate::shell::views::shell::CoreStatusBar),
                std::sync::Arc::new(crate::shell::views::shell::RealWindows),
                std::sync::Arc::new(crate::shell::views::shell::CoreCommandPalette),
            );
            crate::block_on(shell.draw(state, ui))
        })
    }
}

/// Registers the app shell point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.adds(AppEp, || CoreShell);
}
