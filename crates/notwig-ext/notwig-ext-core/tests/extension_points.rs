use notwig_core::{CORE_EXTENSION_ID, CORE_EXTENSION_NAME, NOTWIG_BOTTOM_PANEL_POINT};

#[test]
fn core_bottom_panels_share_one_point_and_use_notwig_core_owner() {
    let descriptors = notwig_ext_core::test_api::panel_registry::core_bottom_panel_descriptors();
    assert_eq!(descriptors.len(), 4);
    assert_eq!(CORE_EXTENSION_NAME, "Notwig Core");

    for (point, owner, id, name) in descriptors {
        assert_eq!(point, NOTWIG_BOTTOM_PANEL_POINT);
        assert_eq!(owner, CORE_EXTENSION_ID);
        assert!(id.starts_with("notwig.core."));
        assert_ne!(name, "");
    }
}
