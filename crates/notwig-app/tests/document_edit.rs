use notwig_app::workspace::{EditError, UndoPolicy, Workspace};
use notwig_core::{ArrangerSelection, CommandPayload, Rational, TrackKind};

#[test]
fn duplicate_track_is_one_undo_entry_and_one_rebuild() {
    let mut workspace = Workspace::new_empty().unwrap();
    let track = workspace.create_track(TrackKind::Instrument).unwrap();
    workspace
        .create_midi_clip(
            track,
            notwig_core::RangeMus::new(Rational::zero(), Rational::new(4, 1)).unwrap(),
        )
        .unwrap();
    let before = workspace.engine_build_requests();
    let copy = workspace.duplicate_track(track).unwrap();
    assert_eq!(workspace.engine_build_requests(), before + 1);
    assert!(workspace.doc.tracks.contains_key(&copy));
    workspace.undo().unwrap();
    assert!(!workspace.doc.tracks.contains_key(&copy));
    assert!(workspace.doc.tracks.contains_key(&track));
}

#[test]
fn group_tracks_is_one_undo_entry() {
    let mut workspace = Workspace::new_empty().unwrap();
    let first = workspace.create_track(TrackKind::Audio).unwrap();
    let second = workspace.create_track(TrackKind::Audio).unwrap();
    let group = workspace.group_tracks(&[first, second]).unwrap();
    assert!(workspace.doc.tracks.contains_key(&group));
    workspace.undo().unwrap();
    assert!(!workspace.doc.tracks.contains_key(&group));
    assert!(workspace.doc.track_order.roots.contains(&first));
    assert!(workspace.doc.track_order.roots.contains(&second));
}

#[test]
fn stale_and_noop_edits_do_not_commit() {
    let mut workspace = Workspace::new_empty().unwrap();
    let master = workspace.doc.master_track().unwrap();
    let edit = workspace.begin_edit(UndoPolicy::Record);
    workspace
        .apply(CommandPayload::SetTrackComment {
            id: master,
            comment: "outside".into(),
        })
        .unwrap();
    assert!(matches!(workspace.commit_edit(edit), Err(EditError::Stale)));

    let epoch = workspace.edit_epoch();
    let edit = workspace.begin_edit(UndoPolicy::Record);
    workspace.commit_edit(edit).unwrap();
    assert_eq!(workspace.edit_epoch(), epoch);
}

#[test]
fn duplicate_restores_selection_before_and_after() {
    let mut workspace = Workspace::new_empty().unwrap();
    let track = workspace.create_track(TrackKind::Instrument).unwrap();
    let mut before = ArrangerSelection::default();
    before.select_only_track(track);
    workspace.set_arranger_selection(before.clone());
    let copy = workspace.duplicate_track(track).unwrap();
    let mut after = ArrangerSelection::default();
    after.select_only_track(copy);
    workspace.set_arranger_selection(after.clone());
    workspace.undo().unwrap();
    assert_eq!(workspace.selection.arranger, before);
    workspace.redo().unwrap();
    assert_eq!(workspace.selection.arranger, after);
}
