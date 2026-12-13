#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use teilbar_ext::{
    Extension, ExtensionError, ExtensionPackConfig, ExtensionPoint, RemoteTarget, RuntimeRequest,
    teilbar_ext_key, teilbar_ext_point, teilbar_ext_trait,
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
    async fn echo(&self, value: String) -> Result<String, ExtensionError>;
}

pub struct Echoer;

impl Echo for Echoer {
    async fn echo(&self, value: String) -> Result<String, ExtensionError> {
        Ok(value)
    }
}

#[test]
fn local_context_dispatches_directly() {
    let mut extension = Extension::new();
    extension
        .register_extension(EchoPoint, Echoer)
        .expect("matching contract");
    let extension = extension.into_shared();
    let cx = extension.root_cx(
        std::sync::Arc::new(teilbar_ext::LocalRuntimeCalls::default()),
        1,
    );

    let handle = cx.extension(EchoPoint);
    let reply = teilbar_ext::block_on(handle.echo("direct".into())).expect("local call");
    assert_eq!(reply, "direct");
}

#[test]
fn keys_enumerate_and_dispatch() {
    let mut extension = Extension::new();
    extension
        .register_extension(EchoKey("echo.one"), Echoer)
        .expect("first key");
    extension
        .register_extension(EchoKey("echo.two"), Echoer)
        .expect("second key");

    let extension = extension.into_shared();
    let cx = extension.root_cx(
        std::sync::Arc::new(teilbar_ext::LocalRuntimeCalls::default()),
        1,
    );
    let handles = cx.extensions::<EchoKey<'_>>().expect("two targets");
    assert_eq!(handles.len(), 2);
    for handle in handles {
        assert_eq!(
            teilbar_ext::block_on(handle.echo("twice".into())).expect("local call"),
            "twice"
        );
    }
}

#[test]
fn applies_ui_assets() {
    let assets = teilbar_ui::default_assets(1.0);
    let bytes = bitcode::serialize(&assets).unwrap();
    teilbar_ext::update_assets_bytes(&bytes).expect("valid assets");
}

#[test]
fn macro_contract_round_trip() {
    let mut extension = Extension::new();
    extension
        .register_extension(EchoPoint, Echoer)
        .expect("matching contract");

    let implementation_id = extension
        .extension_calls(&<EchoPoint as ExtensionPoint>::id())
        .next()
        .expect("registered implementation")
        .0
        .to_owned();
    let request = RuntimeRequest {
        target: RemoteTarget::new(implementation_id, 1),
        trait_hash: <EchoPoint as ExtensionPoint>::HASH,
        abi_version: <EchoPoint as ExtensionPoint>::ABI_VERSION,
        method: "echo".into(),
        payload: bitcode::serialize(&EchoRequest::echo {
            value: "hello".into(),
        })
        .unwrap(),
    };
    let response = extension.invoke(&request);
    let bytes = response.into_result().expect("successful echo");
    let response: EchoResponse = bitcode::deserialize(&bytes).unwrap();
    let EchoResponse::echo(result) = response;
    assert_eq!(result.unwrap(), "hello");
}
