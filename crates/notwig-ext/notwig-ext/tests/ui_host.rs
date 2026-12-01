use notwig_ext::UiSession;
use notwig_ext::ui_host::UiHostError;
use notwig_ext_api::{UiLayout, UiOp, UiPadding};

#[test]
fn scopes_must_balance() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    session
        .apply(
            handle,
            UiOp::Begin {
                layout: UiLayout::Column {
                    gap: 8.0,
                    padding: UiPadding::ZERO,
                },
            },
        )
        .unwrap();
    session
        .apply(handle, UiOp::Label { text: "A".into() })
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
            UiOp::Begin {
                layout: UiLayout::Column {
                    gap: 0.0,
                    padding: UiPadding::ZERO,
                },
            },
        )
        .unwrap();
    session.begin_child();
    assert_eq!(session.apply(handle, UiOp::End), Err(UiHostError::Scope));
    session.abort_child().unwrap();
    assert_eq!(session.depth(), 1);
}

#[test]
fn child_abort_rolls_back_ops_and_scopes() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    session.begin_child();
    session
        .apply(
            handle,
            UiOp::Begin {
                layout: UiLayout::Row {
                    gap: 0.0,
                    padding: UiPadding::ZERO,
                },
            },
        )
        .unwrap();
    session
        .apply(
            handle,
            UiOp::Button {
                id: "child".into(),
                label: "Child".into(),
                enabled: true,
            },
        )
        .unwrap();
    session.abort_child().unwrap();
    assert_eq!(session.ops().len(), 0);
    assert_eq!(session.depth(), 0);
}

#[test]
fn stale_and_invalid_ops_are_rejected() {
    let mut session = UiSession::new(1, 2);
    let stale = notwig_ext_api::UiHandle::new(9, 9);
    assert_eq!(
        session.apply(stale, UiOp::Separator),
        Err(UiHostError::Stale)
    );
    assert!(matches!(
        session.apply(session.handle(), UiOp::Spacer { size: [-1.0, 0.0] }),
        Err(UiHostError::Invalid(_))
    ));
    assert!(matches!(
        session.apply(
            session.handle(),
            UiOp::GuestEgui {
                key: String::new(),
                size: [1.0, 1.0],
            },
        ),
        Err(UiHostError::Invalid(_))
    ));
}

#[test]
fn unbalanced_child_is_finished_and_rolled_back() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    session.begin_child();
    session
        .apply(
            handle,
            UiOp::Begin {
                layout: UiLayout::Column {
                    gap: 0.0,
                    padding: UiPadding::ZERO,
                },
            },
        )
        .unwrap();
    assert_eq!(session.finish_child(), Err(UiHostError::Unbalanced));
    assert_eq!(session.ops().len(), 0);
    assert_eq!(session.depth(), 0);
    assert_eq!(session.finish(), Ok(Vec::new()));
}

#[test]
fn child_frames_nest() {
    let mut session = UiSession::new(1, 2);
    let handle = session.handle();
    session
        .apply(
            handle,
            UiOp::Begin {
                layout: UiLayout::Column {
                    gap: 0.0,
                    padding: UiPadding::ZERO,
                },
            },
        )
        .unwrap();
    session.begin_child();
    session.begin_child();
    assert_eq!(session.apply(handle, UiOp::End), Err(UiHostError::Scope));
    session.abort_child().unwrap();
    session.finish_child().unwrap();
    assert_eq!(session.depth(), 1);
    assert!(session.apply(handle, UiOp::End).is_ok());
    assert!(session.finish().is_ok());
}
