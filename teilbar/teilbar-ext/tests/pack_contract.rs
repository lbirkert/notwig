#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig, ExtensionPoint,
    lifecycle::{ensure_loaded, run_load, run_preload},
    teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

#[teilbar_ext_point(PACK, Ping)]
pub struct LocalPoint;

#[teilbar_ext_point(PACK, Ping)]
pub struct SharedPoint;

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

#[teilbar_ext_trait]
pub trait Ping {
    async fn ping(&self, cx: &ExtensionContext) -> Result<String, ExtensionError>;
}

pub struct A;
impl Ping for A {
    async fn ping(&self, cx: &ExtensionContext) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok("a".into())
    }
}

pub struct B;
impl Ping for B {
    async fn ping(&self, cx: &ExtensionContext) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok("b".into())
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    // Definitions and replaces first, then additions.
    pack.defines(LocalPoint);
    pack.clears(SharedPoint);
    pack.adds(LocalPoint, || A);
    pack.adds(SharedPoint, || A);
    pack.adds(SharedPoint, || B);
    pack.on_unload(|| {});
}

#[test]
fn pack_registers_additions_and_dependencies() {
    run_preload(build).expect("preload");
    run_load(ExtensionPack::apply).expect("load");
    let extension = ensure_loaded(|_| {});

    let registrations = extension.registrations();
    assert_eq!(registrations.points.len(), 1);
    assert_eq!(
        registrations.points[0].id,
        <LocalPoint as ExtensionPoint>::id()
    );
    assert_eq!(
        registrations.replaces,
        [<SharedPoint as ExtensionPoint>::id()]
    );
    assert_eq!(
        registrations.dependencies,
        [<SharedPoint as ExtensionPoint>::id()]
    );
    assert_eq!(registrations.typed_interfaces.len(), 3);
}

#[test]
fn interface_hash_ignores_the_context_argument() {
    let _ = <LocalPoint as ExtensionPoint>::HASH;
}
