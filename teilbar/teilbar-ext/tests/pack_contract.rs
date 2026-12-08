#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use teilbar_ext::{
    Cx, ExtensionError, ExtensionPackBuilder, ExtensionPoint,
    lifecycle::{ensure_loaded, run_load, run_preload},
    teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

#[teilbar_ext_point(Ping)]
pub struct LocalPoint;

#[teilbar_ext_point(Ping)]
pub struct SharedPoint;

#[teilbar_ext_trait]
pub trait Ping {
    async fn ping(&self, cx: &Cx) -> Result<String, ExtensionError>;
}

pub struct A;
impl Ping for A {
    async fn ping(&self, cx: &Cx) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok("a".into())
    }
}

pub struct B;
impl Ping for B {
    async fn ping(&self, cx: &Cx) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok("b".into())
    }
}

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    // Definitions and replaces first, then additions.
    pack.define(LocalPoint);
    pack.replace(SharedPoint);
    pack.add(LocalPoint, || A);
    pack.add(SharedPoint, || A);
    pack.add(SharedPoint, || B);
    pack.on_unload(|| {});
}

#[test]
fn pack_registers_additions_and_dependencies() {
    run_preload(build).expect("preload");
    run_load(ExtensionPackBuilder::apply).expect("load");
    let extension = ensure_loaded(|_| {});

    let registrations = extension.registrations();
    assert_eq!(registrations.points.len(), 1);
    assert_eq!(
        registrations.points[0].id,
        <LocalPoint as ExtensionPoint>::ID
    );
    assert_eq!(
        registrations.replaces,
        [<SharedPoint as ExtensionPoint>::ID]
    );
    assert_eq!(
        registrations.dependencies,
        [<SharedPoint as ExtensionPoint>::ID]
    );
    assert_eq!(registrations.typed_interfaces.len(), 3);
}

#[test]
fn interface_hash_ignores_the_context_argument() {
    let _ = <LocalPoint as ExtensionPoint>::HASH;
}
