use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig, ExtensionPoint,
    lifecycle::{ensure_loaded, run_load, run_preload},
    teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

#[teilbar_ext_point(PACK, Ping)]
pub struct EmptyPoint;

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

#[teilbar_ext_trait]
pub trait Ping {
    async fn ping(&self, cx: &ExtensionContext) -> Result<(), ExtensionError>;
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.clears(EmptyPoint);
}

#[test]
fn replace_without_add_is_allowed_and_leaves_the_point_empty() {
    run_preload(build).expect("preload");
    run_load(ExtensionPack::apply).expect("load");
    let extension = ensure_loaded(|_| {});

    assert!(extension.registration_error().is_none());
    assert!(
        extension
            .typed_registrations()
            .iter()
            .all(|entry| entry.point != <EmptyPoint as ExtensionPoint>::id())
    );
    let _ = <EmptyPoint as ExtensionPoint>::HASH;
}
