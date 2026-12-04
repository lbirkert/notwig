use notwig_core::ids::{DeviceChain, Track};
use notwig_core::{
    Command, CommandPayload, EngineEffect, Id, Meta, ProjectDoc, SampleRate, apply_in_place,
};
use uuid::Uuid;

fn doc() -> ProjectDoc {
    ProjectDoc::new_template(
        Meta {
            name: "Effects".into(),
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
fn engine_effects_are_classified_by_core() {
    let mut doc = doc();
    let master = doc.master_track().unwrap();
    let outcome = apply_in_place(
        &mut doc,
        &Command::new(CommandPayload::RenameTrack {
            id: master,
            name: "Master".into(),
        }),
    )
    .unwrap();
    assert_eq!(outcome.engine, EngineEffect::Sync);

    let outcome = apply_in_place(
        &mut doc,
        &Command::new(CommandPayload::SetTransport {
            playing: None,
            playhead: None,
            loop_enabled: None,
            loop_range: None,
            metronome: Some(true),
        }),
    )
    .unwrap();
    assert_eq!(outcome.engine, EngineEffect::Metronome);

    let outcome = apply_in_place(&mut doc, &Command::new(CommandPayload::Stop)).unwrap();
    assert_eq!(
        outcome.engine,
        EngineEffect::Transport {
            all_notes_off: true
        }
    );

    let chain = doc.tracks[&master].main_chain;
    let outcome = apply_in_place(
        &mut doc,
        &Command::new(CommandPayload::InsertDevice {
            id: Id::from_uuid(Uuid::from_u128(20)),
            type_id: notwig_core::dsp::stock::TOOL_TYPE_ID.into(),
            version: None,
            kind: notwig_core::DeviceKind::AudioFx,
            target_chain: chain,
            index: None,
            child_chain_ids: Vec::new(),
            name: None,
        }),
    )
    .unwrap();
    assert_eq!(outcome.engine, EngineEffect::Structural);
}
