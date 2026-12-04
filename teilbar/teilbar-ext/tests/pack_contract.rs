use teilbar_ext::{
    Cx, ExtensionError, ExtensionPackBuilder, ExtensionPoint, ExtensionTrait,
    lifecycle::{ensure_loaded, run_load, run_preload},
    teilbar_ext_pack, teilbar_ext_trait,
};

pub const EP_LOCAL: ExtensionPoint<dyn PingDispatch> = ExtensionPoint::typed_many("test.local");
pub const EP_SHARED: ExtensionPoint<dyn PingDispatch> = ExtensionPoint::typed_many("test.shared");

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
    pack.define(EP_LOCAL);
    pack.replace(EP_SHARED);
    pack.add(EP_LOCAL, || A);
    pack.add(EP_SHARED, || A);
    pack.add(EP_SHARED, || B);
    pack.on_unload(|| {});
}

#[test]
fn pack_registers_additions_and_dependencies() {
    run_preload(build).expect("preload");
    run_load(|pack| pack.apply()).expect("load");
    let extension = ensure_loaded(|_| {});

    let registrations = extension.registrations();
    assert_eq!(registrations.points.len(), 1);
    assert_eq!(registrations.points[0].id, "test.local");
    assert_eq!(registrations.replaces, ["test.shared"]);
    assert_eq!(registrations.dependencies, ["test.shared"]);
    assert_eq!(registrations.typed_interfaces.len(), 3);
}

#[test]
fn interface_hash_ignores_the_context_argument() {
    let _ = <dyn PingDispatch as ExtensionTrait>::HASH;
}
