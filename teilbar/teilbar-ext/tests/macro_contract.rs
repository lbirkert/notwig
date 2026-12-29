use std::sync::Arc;

use teilbar_ext::{
    Extension, ExtensionContext, ExtensionError, ExtensionPackConfig, ExtensionPlatform,
    StateStore, teilbar_ext_key, teilbar_ext_point, teilbar_ext_trait,
};

#[teilbar_ext_point(PACK, Echo, count = 1)]
pub struct EchoPoint;

#[teilbar_ext_key(Echo)]
pub struct EchoKey<'a>(&'a str);

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

#[teilbar_ext_trait]
pub trait Echo {
    fn echo(&self, value: String) -> Result<String, ExtensionError>;
}

pub struct Echoer;

impl Echo for Echoer {
    fn echo(&self, value: String) -> Result<String, ExtensionError> {
        Ok(value)
    }
}

fn context(extension: &Extension) -> ExtensionContext {
    ExtensionContext::new(
        extension.catalog(),
        StateStore::default(),
        ExtensionPlatform::current(),
    )
}

#[test]
fn macro_contract_round_trip() {
    let mut extension = Extension::new();
    extension
        .register_extension(EchoPoint, Arc::new(Echoer))
        .expect("matching contract");
    let extension = Arc::new(extension);
    let reply = context(&extension)
        .extension(EchoPoint)
        .echo("hello".into())
        .expect("successful echo");
    assert_eq!(reply, "hello");
}

#[test]
fn keyed_contract_round_trip() {
    let mut extension = Extension::new();
    extension
        .register_extension(EchoKey("echo.one"), Arc::new(Echoer))
        .expect("first key");
    extension
        .register_extension(EchoKey("echo.two"), Arc::new(Echoer))
        .expect("second key");
    let extension = Arc::new(extension);
    let cx = context(&extension);
    let handles = cx.extensions(EchoKey(""));
    assert_eq!(handles.len(), 2);
    for handle in &handles {
        assert_eq!(handle.echo("twice".into()).expect("echo"), "twice");
    }
}
