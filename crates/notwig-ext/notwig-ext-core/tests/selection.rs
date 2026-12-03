use notwig_core::ids::{Clip, Id};
use notwig_core::selection::{
    ArrangerSelection, EditorSelection, MidiSelection, ProjectSelection, SelectionGroup,
};
use notwig_core::{NoteId, ProjectDoc};
use notwig_ext_core::AppUiState;
use uuid::Uuid;

fn empty_doc() -> ProjectDoc {
    ProjectDoc::new_template(
        notwig_core::Meta {
            name: "Selection".into(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: notwig_core::SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        Id::<notwig_core::ids::Track>::from_uuid(Uuid::from_u128(1)),
        Id::<notwig_core::ids::DeviceChain>::from_uuid(Uuid::from_u128(2)),
    )
    .unwrap()
}

#[test]
fn midi_editor_selection_round_trips_through_canonical_state() {
    let mut ui = AppUiState::default();
    let clip = Id::<Clip>::from_uuid(Uuid::from_u128(10));
    ui.open_midi_editor(clip);
    let note = NoteId::from_uuid(Uuid::from_u128(11));
    let mut notes = SelectionGroup::default();
    notes.insert(note);
    let selection = ProjectSelection {
        arranger: ArrangerSelection::default(),
        editor: Some(EditorSelection::Midi(MidiSelection {
            clip_id: clip,
            notes,
            time: None,
        })),
    };
    ui.apply_selection(&selection);
    assert_eq!(ui.project_selection(&empty_doc()), selection);
}
