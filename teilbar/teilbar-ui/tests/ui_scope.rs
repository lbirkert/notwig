use egui::{Pos2, Rect};
use teilbar_ui::ui_layout::{UiKind, UiNode};
use teilbar_ui::{Padding, UiBuilder, UiInput, default_assets, ui_scope, update_assets};

fn children(node: &UiNode) -> &[UiNode] {
    match &node.kind {
        UiKind::Column { children, .. } | UiKind::Row { children, .. } => children,
        _ => panic!("expected a column or row node"),
    }
}

#[test]
fn ui_scope_shadows_ui_and_adds_the_child() {
    update_assets(default_assets(1.0));
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 300.0));
    let mut ui = UiBuilder::new(rect, UiInput::default());

    ui_scope!(ui.column(4.0, Padding::ZERO), {
        ui.label("body");
        ui_scope!(ui.row(2.0, Padding::ZERO), {
            ui.label("left");
            ui.label("right");
        });
        ui.label("after");
    });

    ui.label("sibling");

    let root = ui.finish();
    let root_children = children(&root);
    assert_eq!(root_children.len(), 2);

    let scoped = &root_children[0];
    let scoped_children = children(scoped);
    assert_eq!(scoped_children.len(), 3);
    assert_eq!(children(&scoped_children[1]).len(), 2);
    assert!(matches!(root_children[1].kind, UiKind::Label { .. }));
}

fn add_failing_scope(ui: &mut UiBuilder, fail: bool) -> Result<(), &'static str> {
    ui_scope!(ui.column(4.0, Padding::ZERO), {
        ui.label("maybe");
        if fail {
            return Err("nope");
        }
    });
    Ok(())
}

#[test]
fn ui_scope_drops_the_child_on_early_return() {
    update_assets(default_assets(1.0));
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 300.0));
    let mut ui = UiBuilder::new(rect, UiInput::default());

    assert!(add_failing_scope(&mut ui, true).is_err());

    let root = ui.finish();
    assert!(matches!(root.kind, UiKind::Spacer { .. }));
}
