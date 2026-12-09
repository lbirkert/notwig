use std::sync::Arc;

use egui::RawInput;
use notwig_app::ui_host::UiHost;
use notwig_core::ids::{DeviceChain, Track};
use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
use notwig_contracts::{CoreExtensionRegistry, ExtensionError, Task, UiBuilder};
use notwig_ext_core::{AppUiState, CoreUiState, EP_CORE_SHELL, RuntimeView, ShellRegion};
use uuid::Uuid;

struct ButtonShell;

impl ShellRegion for ButtonShell {
    fn draw(
        &self,
        _state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        if ui.button_with_id("test.button", "Press").pressed() {
            // The host observes the action and retains active/focus state.
        }
        Task::ready(Ok(ui))
    }
}

fn id<T>(n: u128) -> Id<T> {
    Id::from_uuid(Uuid::from_u128(n))
}

fn doc() -> ProjectDoc {
    ProjectDoc::new_template(
        Meta {
            name: "Host".into(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        id::<Track>(1),
        id::<DeviceChain>(100),
    )
    .unwrap()
}

fn button_app() -> notwig_ext_core::AppExtension {
    let mut registry = CoreExtensionRegistry::new();
    registry
        .register(
            EP_CORE_SHELL,
            "test.button-shell",
            Arc::new(ButtonShell) as Arc<dyn ShellRegion>,
        )
        .unwrap();
    notwig_ext_core::AppExtension::from_registry(&registry)
}

#[test]
fn press_captures_active_and_focus_then_release_clears_active() {
    let context = egui::Context::default();
    let app = button_app();
    let host = UiHost::new(context.clone());
    let doc = doc();
    let runtime = RuntimeView::default();
    let mut ui_state = AppUiState::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pointer = egui::pos2(10.0, 10.0);

    let _ = context.run(
        RawInput {
            screen_rect: Some(rect),
            events: vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::PointerButton {
                    pos: pointer,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let (actions, _, _) = host.draw_core(ctx, rect, &app, &mut state);
            assert!(actions.iter().any(|action| action.id == "test.button"));
        },
    );
    assert_eq!(ui_state.ui_active_id.as_deref(), Some("test.button"));
    assert_eq!(ui_state.ui_focus_id.as_deref(), Some("test.button"));

    let _ = context.run(
        RawInput {
            screen_rect: Some(rect),
            events: vec![egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = host.draw_core(ctx, rect, &app, &mut state);
        },
    );
    assert_eq!(ui_state.ui_active_id, None);
}

use notwig_app::ui_renderer::Renderer;
use notwig_ext_core::ui_layout::{Padding, PlacedKind, PlacedNode};

fn find_label(node: &PlacedNode, text: &str) -> Option<egui::Rect> {
    if let PlacedKind::Label {
        text: node_text, ..
    } = &node.kind
        && node_text == text
    {
        return Some(node.rect);
    }
    node.children
        .iter()
        .find_map(|child| find_label(child, text))
}

#[test]
fn long_labels_wrap_to_the_available_width() {
    let context = egui::Context::default();
    notwig_ext_core::configure(&context);
    let _ = context.run(RawInput::default(), |_| {});
    notwig_ext_core::update_ui_assets(context.pixels_per_point());
    let renderer = Renderer::new(context);
    let text = "This is a long paragraph that must wrap across several lines without overlapping the controls below it.";
    let mut builder = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(240.0, 300.0)),
        notwig_ext_core::UiInput::default(),
    );
    let mut column = builder.column(0.0, Padding::same(8.0));
    column.label(text);
    let after = column.button_with_id("after.label", "After");
    builder.add(column);

    let scene = renderer.layout(&builder.finish(), egui::vec2(240.0, 300.0));
    let label = find_label(&scene.root, text).expect("wrapped label");
    assert!(label.width() <= 240.0);
    assert!(label.height() > 20.0, "label did not wrap: {label:?}");
    assert!(
        after.rect.top() >= label.bottom(),
        "content after a wrapped label must not overlap it"
    );
}

#[test]
fn focus_traversal_wraps_in_both_directions() {
    let order = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
    assert_eq!(
        notwig_app::ui_host::advance_focus(&order, None, false).as_deref(),
        Some("a")
    );
    assert_eq!(
        notwig_app::ui_host::advance_focus(&order, Some("a"), false).as_deref(),
        Some("b")
    );
    assert_eq!(
        notwig_app::ui_host::advance_focus(&order, Some("c"), false).as_deref(),
        Some("a")
    );
    assert_eq!(
        notwig_app::ui_host::advance_focus(&order, Some("a"), true).as_deref(),
        Some("c")
    );
}
