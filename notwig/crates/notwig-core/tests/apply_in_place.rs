use notwig_core::ids::{DeviceChain, Track};
use notwig_core::{
    Command, CommandPayload, Id, Meta, ProjectDoc, SampleRate, apply_in_place, finalize,
};
use uuid::Uuid;

fn doc() -> ProjectDoc {
    ProjectDoc::new_template(
        Meta {
            name: "Draft".into(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        Id::<Track>::from_uuid(Uuid::from_u128(1)),
        Id::<DeviceChain>::from_uuid(Uuid::from_u128(2)),
    )
    .unwrap()
}

#[test]
fn apply_in_place_defers_validation_and_revision() {
    let mut doc = doc();
    let revision = doc.revision;
    let master = doc.master_track().unwrap();
    let outcome = apply_in_place(
        &mut doc,
        &Command::new(CommandPayload::SetTrackComment {
            id: master,
            comment: "draft".into(),
        }),
    )
    .unwrap();
    assert_eq!(doc.revision, revision);
    assert_eq!(doc.tracks[&master].comment, "draft");
    assert!(outcome.affected.tracks.contains(&master));

    assert_eq!(finalize(&mut doc).unwrap(), revision + 1);
    assert_eq!(doc.revision, revision + 1);
}
