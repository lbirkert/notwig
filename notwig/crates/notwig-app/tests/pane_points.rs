//! Core panes draw through their Teilbar points using published frame state.

use egui::{Rect, pos2, vec2};
use notwig_ext_core::{AppBarEp, PACK, UiFrameState, block_on, build};
use notwig_shell::ui_layout::{PlacedKind, PlacedNode};
use teilbar::{Runtime, RuntimeConfig};
use teilbar_ui::{UiBuilder, UiInput};

fn labels(node: &PlacedNode, out: &mut Vec<String>) {
    if let PlacedKind::Label { text, .. } = &node.kind {
        out.push(text.clone());
    }
    for child in &node.children {
        labels(child, out);
    }
}

fn find_label(node: &PlacedNode, text: &str) -> bool {
    if let PlacedKind::Label { text: found, .. } = &node.kind
        && found.contains(text)
    {
        return true;
    }
    node.children.iter().any(|child| find_label(child, text))
}

#[test]
fn app_bar_point_draws_the_published_project_name() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .with_state(UiFrameState {
            project_name: "Demo Project".to_owned(),
            tempo_bpm: 132.0,
            ..UiFrameState::default()
        })
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

    let cx = runtime.context();
    assert_eq!(
        cx.state::<UiFrameState>()
            .map(|state| state.project_name.clone())
            .as_deref(),
        Some("Demo Project")
    );

    let handle = cx.extension(AppBarEp);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 28.0));
    let builder = UiBuilder::new(rect, UiInput::default());
    let builder = block_on(handle.draw(builder)).expect("app bar draw");

    let renderer = notwig_ui::Renderer::new(egui::Context::default());
    let scene = renderer.layout(&builder.finish(), rect.size());
    let mut found = Vec::new();
    labels(&scene.root, &mut found);
    assert!(
        find_label(&scene.root, "Demo Project"),
        "app bar did not draw the published project name; labels: {found:?}"
    );
}
