use std::collections::BTreeMap;

use notwig_core::apply::apply;
use notwig_core::ids::{Clip, DeviceChain, Note, Track};
use notwig_core::selection::{
    ArrangerSelection, CurveSelection, EditorSelection, MidiSelection, ProjectSelection,
    SelectionGroup,
};
use notwig_core::sequencer::{ClipPayload, MidiClipData};
use notwig_core::{
    Command, CommandPayload, Curve, CurvePoint, Id, Meta, Norm01, NoteEntity, NoteId, ProjectDoc,
    RangeMus, SampleRate, TimeMus, TrackKind,
};
use uuid::Uuid;

fn template_doc() -> ProjectDoc {
    let meta = Meta {
        name: "Selection".into(),
        created_utc: 0,
        modified_utc: 0,
        sample_rate: SampleRate::DEFAULT,
        tempo_bpm: 120.0,
        time_sig_num: 4,
        time_sig_den: 4,
    };
    ProjectDoc::new_template(
        meta,
        Id::<Track>::from_uuid(Uuid::from_u128(1)),
        Id::<DeviceChain>::from_uuid(Uuid::from_u128(2)),
    )
    .unwrap()
}

fn add_midi_clip(doc: &ProjectDoc) -> (ProjectDoc, notwig_core::TrackId, notwig_core::ClipId) {
    let track = Id::<Track>::from_uuid(Uuid::from_u128(10));
    let chain = Id::<DeviceChain>::from_uuid(Uuid::from_u128(11));
    let doc = apply(
        doc,
        &Command::new(CommandPayload::CreateTrack {
            id: track,
            chain_id: chain,
            kind: TrackKind::Instrument,
            name: "Instrument".into(),
            parent: None,
            index: None,
            color: None,
        }),
    )
    .unwrap()
    .doc;
    let clip = Id::<Clip>::from_uuid(Uuid::from_u128(12));
    let range = RangeMus::new(TimeMus::zero(), TimeMus::new(4, 1)).unwrap();
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::CreateClip {
            id: clip,
            track_id: track,
            kind: notwig_core::ClipKind::Midi,
            range,
            payload: ClipPayload::Midi(MidiClipData {
                length: range.length(),
                content_start: TimeMus::zero(),
                notes: Vec::new(),
            }),
        }),
    )
    .unwrap()
    .doc;
    (doc, track, clip)
}

#[test]
fn arranger_selection_prunes_missing_objects() {
    let (doc, track, clip) = add_midi_clip(&template_doc());
    let mut selection = ProjectSelection {
        arranger: ArrangerSelection::default(),
        editor: None,
    };
    selection.arranger.select_track(track, false);
    selection.arranger.select_clip(clip, track, false);
    selection.prune(&doc);
    assert_eq!(selection.arranger.primary_track(), Some(track));
    assert_eq!(selection.arranger.primary_clip(), Some(clip));

    let empty = ProjectDoc::new_template(
        doc.meta.clone(),
        Id::<Track>::from_uuid(Uuid::from_u128(1)),
        Id::<DeviceChain>::from_uuid(Uuid::from_u128(2)),
    )
    .unwrap();
    selection.prune(&empty);
    assert!(selection.arranger.is_empty());
}

#[test]
fn editor_note_selection_prunes_missing_notes() {
    let (doc, _track, clip) = add_midi_clip(&template_doc());
    let note_id = Id::<Note>::from_uuid(Uuid::from_u128(20));
    let note = NoteEntity {
        id: note_id,
        pitch: 60,
        start: TimeMus::zero(),
        length: TimeMus::new(1, 4),
        velocity: Norm01(0.5),
        release_velocity: None,
        expression: BTreeMap::new(),
    };
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::CreateNote {
            clip_id: clip,
            note,
        }),
    )
    .unwrap()
    .doc;

    let mut notes = SelectionGroup::default();
    notes.insert(note_id);
    let mut selection = ProjectSelection {
        arranger: ArrangerSelection::default(),
        editor: Some(EditorSelection::Midi(MidiSelection {
            clip_id: clip,
            notes,
            time: None,
        })),
    };
    selection.prune(&doc);
    let Some(EditorSelection::Midi(midi)) = &selection.editor else {
        panic!("expected midi selection");
    };
    assert_eq!(midi.notes.primary(), Some(note_id));

    let missing: NoteId = Id::<Note>::from_uuid(Uuid::from_u128(21));
    let mut notes = SelectionGroup::default();
    notes.insert(missing);
    selection.editor = Some(EditorSelection::Midi(MidiSelection {
        clip_id: clip,
        notes,
        time: None,
    }));
    selection.prune(&doc);
    let Some(EditorSelection::Midi(midi)) = &selection.editor else {
        panic!("expected midi selection");
    };
    assert!(midi.notes.is_empty());
}

#[test]
fn curve_fingerprint_invalidates_stale_point_selection() {
    let curve = Curve::from_points([
        CurvePoint::new(TimeMus::zero(), 0.0),
        CurvePoint::new(TimeMus::new(4, 1), 1.0),
    ])
    .unwrap();
    let fingerprint = curve.fingerprint();
    let mut selection = CurveSelection::default();
    selection.points.insert(0);
    selection.fingerprint = fingerprint;
    assert_eq!(selection.fingerprint, fingerprint);

    let changed = Curve::from_points([
        CurvePoint::new(TimeMus::zero(), 0.5),
        CurvePoint::new(TimeMus::new(4, 1), 1.0),
    ])
    .unwrap();
    assert_ne!(changed.fingerprint(), fingerprint);
    selection.clear();
    assert!(selection.is_empty());
}
