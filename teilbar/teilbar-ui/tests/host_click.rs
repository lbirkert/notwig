use egui::{Event, PointerButton, Pos2, RawInput, Rect};
use teilbar_ui::{UiBuilder, UiHost};

fn click_input(pos: Pos2) -> RawInput {
    RawInput {
        events: vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..RawInput::default()
    }
}

#[test]
fn host_replays_a_click_that_arrives_as_one_input_snapshot() {
    let context = egui::Context::default();
    let mut host = UiHost::new(context.clone());
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(200.0, 100.0));
    let pos = Pos2::new(5.0, 5.0);

    let _ = context.run(click_input(pos), |context| {
        host.show(context, rect, |mut ui: UiBuilder| {
            let _ = ui.button("target").clicked();
            let _ = ui.response();
            ui
        });
    });

    let mut clicked_replay = false;
    let _ = context.run(RawInput::default(), |context| {
        host.show(context, rect, |mut ui: UiBuilder| {
            clicked_replay = ui.button("target").clicked();
            let _ = ui.response();
            ui
        });
    });

    assert!(
        clicked_replay,
        "collapsed press+release must replay as a click"
    );
}
