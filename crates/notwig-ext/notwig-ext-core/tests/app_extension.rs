use std::sync::Arc;

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ids::{DeviceChain, Track};
use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
use notwig_ext_api::{ExtensionError, Task, UiBuilder, UiInput, block_on};
use notwig_ext_core::{
    AppExtension, ArrangerRegion, BODY_LEAF, BuilderArrangerRegion, BuilderShellRegion,
    BuilderSidebarRegion, CoreUiState, EP_CORE_ARRANGER, EP_CORE_SHELL, NotwigUi, RuntimeView,
    ShellRegion, SidebarRegion,
};
use uuid::Uuid;

fn id<T>(n: u128) -> Id<T> {
    Id::from_uuid(Uuid::from_u128(n))
}

fn doc() -> ProjectDoc {
    let meta = Meta {
        name: "App extension".into(),
        created_utc: 0,
        modified_utc: 0,
        sample_rate: SampleRate::DEFAULT,
        tempo_bpm: 120.0,
        time_sig_num: 4,
        time_sig_den: 4,
    };
    ProjectDoc::new_template(meta, id::<Track>(1), id::<DeviceChain>(100)).unwrap()
}

struct Shell;

impl ShellRegion for Shell {
    fn draw(
        &self,
        _state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Shell");
        Task::ready(Ok(ui))
    }
}

struct Arranger;

impl ArrangerRegion for Arranger {
    fn draw(
        &self,
        _state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Arranger");
        Task::ready(Ok(ui))
    }
}

fn ctx() -> egui::Context {
    egui::Context::default()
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
        .register(
            EP_CORE_SHELL,
            "test.shell",
            Arc::new(Shell) as Arc<dyn ShellRegion>,
        )
        .unwrap();
    registry
        .register(
            EP_CORE_ARRANGER,
            "test.arranger",
            Arc::new(Arranger) as Arc<dyn ArrangerRegion>,
        )
        .unwrap();

    let app = AppExtension::from_registry(&registry);
    let mut ui_state = NotwigUi::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(app.draw_with(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn core_app_without_regions_draws_the_legacy_leaf() {
    let app = AppExtension::default();
    let mut ui_state = NotwigUi::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(app.draw_with(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_shell_emits_the_body_leaf() {
    let mut registry = notwig_ext_api::CoreExtensionRegistry::new();
    registry
        .register(
            EP_CORE_SHELL,
            "test.builder-shell",
            Arc::new(BuilderShellRegion::default()) as Arc<dyn ShellRegion>,
        )
        .unwrap();
    let app = AppExtension::from_registry(&registry);
    let mut ui_state = NotwigUi::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(app.draw_with(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(scene.guest_leaves().any(|(key, _)| key == BODY_LEAF));
}

#[test]
fn builder_shell_composes_the_sidebar() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion),
    );
    let mut ui_state = NotwigUi::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(scene.guest_leaves().any(|(key, _)| key == BODY_LEAF));
}

#[test]
fn builder_sidebar_draws_an_empty_selection() {
    let region = BuilderSidebarRegion;
    let mut ui_state = NotwigUi::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().x > 0.0);
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_arranger_draws_the_empty_timeline() {
    let region = BuilderArrangerRegion;
    let mut ui_state = NotwigUi::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().x > 0.0);
    assert!(ui.size().y > 0.0);
}
