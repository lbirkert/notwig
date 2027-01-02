use teilbar_ext::{
    ExtensionError, ExtensionPack, ExtensionPackConfig, ExtensionPoint, teilbar_ext_key,
    teilbar_ext_pack, teilbar_ext_point,
};

#[teilbar_ext_point(PACK, Ping)]
pub struct EmptyPoint;

#[teilbar_ext_key(Ping)]
pub struct PingKey;

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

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
    assert_eq!(
        <EmptyPoint as ExtensionPoint>::HASH,
        <PingKey as ExtensionPoint>::HASH
    );
}
