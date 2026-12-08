#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use teilbar::{
    Runtime, RuntimeConfig,
    teilbar_ext::{
        ExtensionError, ExtensionPackBuilder, ExtensionPoint, teilbar_ext_pack, teilbar_ext_point,
        teilbar_ext_trait,
    },
};

#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, name: String) -> Result<String, ExtensionError>;
}

#[teilbar_ext_point(Greeter, count = 1)]
pub struct GreeterPoint;

pub struct Hello;
impl Greeter for Hello {
    async fn greet(&self, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}!"))
    }
}

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(GreeterPoint);
    pack.add(GreeterPoint, || Hello);
}

#[test]
fn root_context_calls_internal_extensions_directly() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(build)
        .build()
        .expect("runtime");

    let cx = runtime.context();
    let call = cx.extension(GreeterPoint).greet("Ada".into());
    let reply = runtime.block_on(call).expect("internal call");
    assert_eq!(reply, "Hello, Ada!");
}

#[test]
fn root_context_sees_loaded_points() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(build)
        .build()
        .expect("runtime");
    assert!(
        runtime
            .points()
            .iter()
            .any(|point| point.id == <GreeterPoint as ExtensionPoint>::ID)
    );
}
