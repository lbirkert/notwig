use notwig_ext::UiSession;
use notwig_ext::ui_host::UiHostError;
use notwig_ext_api::{UiLayout, UiOp};

#[test]
fn scopes_must_balance() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    session
        .apply(
            handle,
            0,
            UiOp::Begin {
                layout: UiLayout::Column,
                gap: 8.0,
                padding: [0.0; 4],
            },
        )
        .unwrap();
    session
        .apply(handle, 0, UiOp::Label { text: "A".into() })
        .unwrap();
    assert_eq!(session.depth(), 1);
    assert_eq!(session.finish(), Err(UiHostError::Unbalanced));
}

#[test]
fn child_cannot_close_parent_scope() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    session
        .apply(
            handle,
            0,
            UiOp::Begin {
                layout: UiLayout::Column,
                gap: 0.0,
                padding: [0.0; 4],
            },
        )
        .unwrap();
    let floor = session.child_floor();
    assert_eq!(
        session.apply(handle, floor, UiOp::End),
        Err(UiHostError::Scope)
    );
    assert_eq!(session.depth(), 1);
}

#[test]
fn child_checkpoint_rolls_back_ops_and_scopes() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    let checkpoint = session.checkpoint();
    session
        .apply(
            handle,
            0,
            UiOp::Begin {
                layout: UiLayout::Row,
                gap: 0.0,
                padding: [0.0; 4],
            },
        )
        .unwrap();
    session
        .apply(
            handle,
            0,
            UiOp::Button {
                id: "child".into(),
                label: "Child".into(),
                enabled: true,
            },
        )
        .unwrap();
    session.rollback(checkpoint);
    assert_eq!(session.ops().len(), 0);
    assert_eq!(session.depth(), 0);
}

#[test]
fn stale_and_invalid_ops_are_rejected() {
    let mut session = UiSession::new(1, 2);
    let stale = notwig_ext_api::UiHandle::new(9, 9);
    assert_eq!(
        session.apply(stale, 0, UiOp::Separator),
        Err(UiHostError::Stale)
    );
    assert!(matches!(
        session.apply(session.handle(), 0, UiOp::Spacer { size: [-1.0, 0.0] }),
        Err(UiHostError::Invalid(_))
    ));
}
