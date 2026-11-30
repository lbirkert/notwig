use notwig_app::workspace::Workspace;
use notwig_core::{ArrangerSelection, CommandPayload, TrackKind};

#[test]
fn selection_is_canonical_and_restored_by_undo() {
    let mut workspace = Workspace::new_empty().unwrap();
    let track = workspace.create_track(TrackKind::Audio).unwrap();
    let mut selection = ArrangerSelection::default();
    selection.select_only_track(track);
    workspace.set_arranger_selection(selection.clone());

    let epoch = workspace.edit_epoch();
    workspace.set_arranger_selection(selection.clone());
    assert_eq!(workspace.edit_epoch(), epoch);

    workspace
        .apply(CommandPayload::DeleteTrack { id: track })
        .unwrap();
    assert!(workspace.selection.arranger.is_empty());
    assert_eq!(workspace.edit_epoch(), epoch + 1);

    workspace.undo().unwrap();
    assert_eq!(workspace.selection.arranger.primary_track(), Some(track));
    assert!(workspace.edit_epoch() > epoch + 1);

    workspace.redo().unwrap();
    assert!(workspace.selection.arranger.is_empty());
}
