use teilbar_ext::{
    ExtensionError, ExtensionPack, ExtensionPackConfig, ExtensionPoint, teilbar_ext_pack,
    teilbar_ext_point, teilbar_ext_trait,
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
    fn ping(&self) -> Result<(), ExtensionError>;
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.clears(EmptyPoint);
}

#[test]
fn replace_without_add_is_allowed_and_leaves_the_point_empty() {
    let mut pack = ExtensionPack::new();
    build(&mut pack);
    let extension = pack.into_runtime();

    assert!(
        extension
            .typed_registrations()
            .iter()
            .all(|entry| entry.point != <EmptyPoint as ExtensionPoint>::id())
    );
    let _ = <EmptyPoint as ExtensionPoint>::HASH;
}
