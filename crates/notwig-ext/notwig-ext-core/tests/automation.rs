use notwig_core::automation::{AutomationLane, AutomationTarget, TrackParam};
use notwig_core::ids::{DeviceChain, Track};
use notwig_core::protocol::{Command, CommandPayload};
use notwig_core::tracks::TrackKind;
use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
use notwig_ext_core::{NotwigUi, OpenedEditor, RuntimeView};
use uuid::Uuid;

fn id<T>(n: u128) -> Id<T> {
    Id::from_uuid(Uuid::from_u128(n))
}

fn doc() -> (ProjectDoc, AutomationLane) {
    let meta = Meta {
        name: "Automation UI".into(),
        created_utc: 0,
        modified_utc: 0,
        sample_rate: SampleRate::DEFAULT,
        tempo_bpm: 120.0,
        time_sig_num: 4,
        time_sig_den: 4,
    };
    let mut doc = ProjectDoc::new_template(meta, id::<Track>(1), id::<DeviceChain>(100)).unwrap();
    let track = id::<Track>(2);
    doc = notwig_core::apply(
        &doc,
        &Command::new(CommandPayload::CreateTrack {
            id: track,
            chain_id: id::<DeviceChain>(200),
            kind: TrackKind::Audio,
            name: "Audio".into(),
            parent: None,
            index: None,
            color: None,
        }),
    )
    .unwrap()
    .doc;
    let lane = AutomationLane {
        id: id::<notwig_core::ids::AutomationLane>(300),
        track_id: track,
        target: AutomationTarget::Track {
            track_id: track,
            param: TrackParam::Pan,
        },
        value_min: -1.0,
        value_max: 1.0,
        bipolar: true,
        curve: notwig_core::Curve::from_points([
            notwig_core::CurvePoint::new(notwig_core::TimeMus::zero(), -1.0),
            notwig_core::CurvePoint::new(notwig_core::TimeMus::new(4, 1), 1.0),
        ])
        .unwrap(),
    };
    doc = notwig_core::apply(
        &doc,
        &Command::new(CommandPayload::CreateAutomationLane { lane: lane.clone() }),
    )
    .unwrap()
    .doc;
    (doc, lane)
}

#[test]
fn automation_editor_renders_for_a_lane() {
    let (doc, lane) = doc();
    let mut ui = NotwigUi::default();
    ui.open_automation_editor(lane.id, lane.curve.clone());
    let ctx = egui::Context::default();
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(1280.0, 900.0),
            )),
            ..Default::default()
        },
        |ctx| {
            ui.show(ctx, &doc, &RuntimeView::default());
        },
    );
    assert_eq!(ui.currently_opened, Some(OpenedEditor::AutomationEditor));
}
