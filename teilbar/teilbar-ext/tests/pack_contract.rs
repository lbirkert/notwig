use std::sync::Arc;

use teilbar_ext::{
    ExtensionError, ExtensionPack, ExtensionPackConfig, ExtensionPoint, teilbar_ext_key,
    teilbar_ext_pack, teilbar_ext_point,
};

#[teilbar_ext_point(PACK, Ping)]
pub struct LocalPoint;

#[teilbar_ext_point(PACK, Ping)]
pub struct SharedPoint;

#[teilbar_ext_key(Ping)]
pub struct PingKey;

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

pub trait Ping {
    fn ping(&self) -> Result<String, ExtensionError>;
}

pub struct A;
impl Ping for A {
    fn ping(&self) -> Result<String, ExtensionError> {
        Ok("a".into())
    }
}

pub struct B;
impl Ping for B {
    fn ping(&self) -> Result<String, ExtensionError> {
        Ok("b".into())
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.defines(LocalPoint);
    pack.clears(SharedPoint);
    pack.adds(LocalPoint, || Arc::new(A));
    pack.adds(SharedPoint, || Arc::new(A));
    pack.adds(SharedPoint, || Arc::new(B));
    pack.on_unload(|| {});
}

#[test]
fn pack_registers_additions_and_dependencies() {
    let mut pack = ExtensionPack::new();
    build(&mut pack);
    let extension = pack.into_runtime();

    assert_eq!(extension.points().len(), 1);
    assert_eq!(
        extension.points()[0].id,
        <LocalPoint as ExtensionPoint>::id()
    );
    assert_eq!(
        extension.declared_replaces(),
        [<SharedPoint as ExtensionPoint>::id()].into()
    );
    assert_eq!(
        extension.declared_dependencies(),
        [<SharedPoint as ExtensionPoint>::id()].into()
    );
    assert_eq!(extension.typed_registrations().len(), 3);
}

#[test]
fn interface_hash_ignores_the_context_argument() {
    assert_eq!(
        <LocalPoint as ExtensionPoint>::HASH,
        <PingKey as ExtensionPoint>::HASH
    );
}
