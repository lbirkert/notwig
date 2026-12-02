use std::sync::Arc;

use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_api::{
    AppExtension as AppExtensionTrait, ArrangerExtension, AudioEditorBottomPanelExtension,
    EP_NOTWIG_ARRANGER, EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL, EP_NOTWIG_SIDEBAR, ExtensionError,
    SidebarExtension, Task, UiBuilder, UiInput, block_on,
};
use notwig_ext_core::AppExtension;

struct Sidebar;

impl SidebarExtension for Sidebar {
    fn draw(&self, mut ui: UiBuilder) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Sidebar");
        Task::ready(Ok(ui))
    }
}

struct Arranger;

impl ArrangerExtension for Arranger {
    fn draw(&self, mut ui: UiBuilder) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Arranger");
        Task::ready(Ok(ui))
    }
}

struct AudioPanel;

impl AudioEditorBottomPanelExtension for AudioPanel {
    fn draw(&self, mut ui: UiBuilder) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Audio panel");
        Task::ready(Ok(ui))
    }
}

fn root() -> UiBuilder {
    UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0)),
        UiInput::default(),
    )
}

#[test]
fn core_app_composes_regions() {
    let mut registry = notwig_ext_api::CoreExtensionRegistry::new();
    registry
        .register(EP_NOTWIG_SIDEBAR, "test.sidebar", Arc::new(Sidebar))
        .unwrap();
    registry
        .register(EP_NOTWIG_ARRANGER, "test.arranger", Arc::new(Arranger))
        .unwrap();
    registry
        .register(
            EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL,
            "test.audio-panel",
            Arc::new(AudioPanel),
        )
        .unwrap();

    let app = AppExtension::from_registry(&registry);
    let ui = block_on(app.draw(root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn core_app_without_regions_draws_the_legacy_leaf() {
    let app = AppExtension::default();
    let ui = block_on(app.draw(root())).unwrap();
    assert!(ui.size().y > 0.0);
}
