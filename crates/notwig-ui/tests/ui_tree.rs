use egui::emath::{Vec2, vec2};
use notwig_ext_api::{UiLayout, UiOp, UiPadding};
use notwig_renderer::{PlacedKind, Renderer, UiKind};
use notwig_ui::ui_tree::{UiTreeError, tree_from_ops};

fn renderer() -> Renderer {
    let context = egui::Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    Renderer::new(context)
}

#[test]
fn builds_nested_tree_and_guest_leaf() {
    let ops = vec![
        UiOp::Begin {
            layout: UiLayout::Column {
                gap: 4.0,
                padding: UiPadding::all(2.0),
            },
        },
        UiOp::Label {
            text: "Parent".into(),
        },
        UiOp::Begin {
            layout: UiLayout::ScrollVertical,
        },
        UiOp::GuestEgui {
            key: "waveform".into(),
            size: [80.0, 40.0],
        },
        UiOp::End,
        UiOp::End,
    ];

    let tree = tree_from_ops(&ops).unwrap();
    let scene = renderer().layout(&tree, vec2(200.0, 200.0));
    let guests: Vec<_> = scene.guest_leaves().collect();
    assert_eq!(guests.len(), 1);
    assert_eq!(guests[0].0, "waveform");
    assert!(matches!(
        scene.root.children[1].kind,
        PlacedKind::Scroll { .. }
    ));
}

#[test]
fn rejects_unbalanced_ops() {
    let ops = vec![UiOp::Begin {
        layout: UiLayout::Column {
            gap: 0.0,
            padding: UiPadding::ZERO,
        },
    }];
    assert_eq!(tree_from_ops(&ops), Err(UiTreeError::UnclosedScope));
    assert_eq!(tree_from_ops(&[UiOp::End]), Err(UiTreeError::UnexpectedEnd));
}

#[test]
fn empty_scroll_is_an_empty_surface() {
    let ops = vec![
        UiOp::Begin {
            layout: UiLayout::ScrollVertical,
        },
        UiOp::End,
    ];
    let tree = tree_from_ops(&ops).unwrap();
    assert!(matches!(tree.kind, notwig_renderer::UiKind::Scroll { .. }));
}

#[test]
fn button_ids_survive_conversion() {
    let ops = vec![UiOp::Button {
        id: "save".into(),
        label: "Save".into(),
        enabled: true,
    }];
    let tree = tree_from_ops(&ops).unwrap();
    let scene = renderer().layout(&tree, Vec2::splat(200.0));
    let PlacedKind::Button { id, .. } = &scene.root.kind else {
        panic!("expected button");
    };
    assert_eq!(id, "save");
}

#[test]
fn layout_fields_survive_conversion() {
    let ops = vec![
        UiOp::Begin {
            layout: UiLayout::Column {
                gap: 6.0,
                padding: UiPadding {
                    left: 1.0,
                    right: 2.0,
                    top: 3.0,
                    bottom: 4.0,
                },
            },
        },
        UiOp::Label { text: "A".into() },
        UiOp::Label { text: "B".into() },
        UiOp::End,
    ];
    let tree = tree_from_ops(&ops).unwrap();
    let UiKind::Column { gap, padding, .. } = tree.kind else {
        panic!("expected column");
    };
    assert_eq!(gap, 6.0);
    assert_eq!(padding.left, 1.0);
    assert_eq!(padding.right, 2.0);
    assert_eq!(padding.top, 3.0);
    assert_eq!(padding.bottom, 4.0);
}
