use notwig_core::apply::create_track;
use notwig_core::automation::{AutomationLane, AutomationTarget, TrackParam};
use notwig_core::ids::{DeviceChain as DeviceChainMarker, Track};
use notwig_core::protocol::{Command, CommandPayload};
use notwig_core::tracks::TrackKind;
use notwig_core::*;
use uuid::Uuid;

fn id<T>(n: u128) -> Id<T> {
    Id::from_uuid(Uuid::from_u128(n))
}

fn meta() -> Meta {
    Meta {
        name: "Automation".into(),
        created_utc: 0,
        modified_utc: 0,
        sample_rate: SampleRate::DEFAULT,
        tempo_bpm: 120.0,
        time_sig_num: 4,
        time_sig_den: 4,
    }
}

fn doc_with_track() -> (ProjectDoc, TrackId) {
    let mut doc =
        ProjectDoc::new_template(meta(), id::<Track>(1), id::<DeviceChainMarker>(100)).unwrap();
    let track = id::<Track>(2);
    create_track(
        &mut doc,
        track,
        id::<DeviceChainMarker>(200),
        TrackKind::Audio,
        "Track".into(),
        None,
        None,
        None,
    )
    .unwrap();
    (doc, track)
}

fn lane(track: TrackId, n: u128) -> AutomationLane {
    AutomationLane {
        id: id::<notwig_core::ids::AutomationLane>(n),
        track_id: track,
        target: AutomationTarget::Track {
            track_id: track,
            param: TrackParam::Pan,
        },
        value_min: -1.0,
        value_max: 1.0,
        bipolar: true,
        curve: Curve::from_points([
            CurvePoint::new(TimeMus::zero(), -1.0),
            CurvePoint::new(TimeMus::new(4, 1), 1.0),
        ])
        .unwrap(),
    }
}

#[test]
fn creates_and_updates_automation_lane() {
    let (mut doc, track) = doc_with_track();
    let lane = lane(track, 10);
    let result = apply(
        &doc,
        &Command::new(CommandPayload::CreateAutomationLane { lane: lane.clone() }),
    )
    .unwrap();
    doc = result.doc;
    assert_eq!(doc.automation.lanes.len(), 1);
    assert_eq!(
        doc.automation
            .find(track, lane.target)
            .and_then(|lane| lane.curve.point(TimeMus::zero()))
            .map(|point| point.value),
        Some(-1.0)
    );

    let curve = Curve::from_points([
        CurvePoint::new(TimeMus::zero(), 0.0),
        CurvePoint::new(TimeMus::new(8, 1), 0.5),
    ])
    .unwrap();
    let updated = apply(
        &doc,
        &Command::new(CommandPayload::SetAutomationCurve {
            lane_id: lane.id,
            curve: curve.clone(),
        }),
    )
    .unwrap();
    assert_eq!(
        updated.doc.automation.lanes[&lane.id].curve.points(),
        curve.points()
    );
}

#[test]
fn rejects_duplicate_targets_and_out_of_range_values() {
    let (mut doc, track) = doc_with_track();
    let lane = lane(track, 10);
    doc = apply(
        &doc,
        &Command::new(CommandPayload::CreateAutomationLane { lane: lane.clone() }),
    )
    .unwrap()
    .doc;
    let mut duplicate = lane.clone();
    duplicate.id = id::<notwig_core::ids::AutomationLane>(11);
    assert!(matches!(
        apply(
            &doc,
            &Command::new(CommandPayload::CreateAutomationLane { lane: duplicate })
        ),
        Err(CoreError::ValidationFailed { .. })
    ));

    let bad = Curve::from_points([CurvePoint::new(TimeMus::zero(), 2.0)]).unwrap();
    assert!(matches!(
        apply(
            &doc,
            &Command::new(CommandPayload::SetAutomationCurve {
                lane_id: lane.id,
                curve: bad,
            })
        ),
        Err(CoreError::ValidationFailed { .. })
    ));
}
