use teilbar_ext::{
    Cx, ExtensionError, ExtensionPackBuilder, ExtensionPoint, ExtensionTrait,
    lifecycle::{ensure_loaded, run_load, run_preload},
    teilbar_ext_pack, teilbar_ext_trait,
};

pub const EP_EMPTY: ExtensionPoint<dyn PingDispatch> = ExtensionPoint::typed_many("test.empty");

#[teilbar_ext_trait]
pub trait Ping {
    async fn ping(&self, cx: &Cx) -> Result<(), ExtensionError>;
}

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.replace(EP_EMPTY);
}

#[test]
fn replace_without_add_is_allowed_and_leaves_the_point_empty() {
    run_preload(build).expect("preload");
    run_load(|builder| builder.apply()).expect("load");
    let extension = ensure_loaded(|_| {});

    assert!(extension.registration_error().is_none());
    assert!(
        extension
            .typed_registrations()
            .iter()
            .all(|entry| entry.point != "test.empty")
    );
    let _ = <dyn PingDispatch as ExtensionTrait>::HASH;
}
