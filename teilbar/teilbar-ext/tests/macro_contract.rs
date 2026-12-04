#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use teilbar_ext::{
    Extension, ExtensionError, ExtensionPoint, ExtensionTrait, RemoteTarget, RuntimeRequest,
    teilbar_ext_impl, teilbar_ext_trait,
};

pub const EP_ECHO: ExtensionPoint<dyn Echo> = ExtensionPoint::typed_single("test.echo");

#[teilbar_ext_trait]
pub trait Echo {
    async fn echo(&self, value: String) -> Result<String, ExtensionError>;
}

pub struct Echoer;

#[teilbar_ext_impl(Echo)]
impl Echoer {
    async fn echo(&self, value: String) -> Result<String, ExtensionError> {
        Ok(value)
    }
}

#[test]
fn local_context_dispatches_directly() {
    let mut extension = Extension::new();
    extension
        .register_extension(EP_ECHO, Echoer)
        .expect("matching contract");
    let extension = extension.into_shared();
    let cx = extension.root_cx(std::sync::Arc::new(teilbar_ext::LocalHostCalls), 1);

    let handle = cx.extension(EP_ECHO);
    let reply = teilbar_ext::block_on(handle.echo("direct".into())).expect("local call");
    assert_eq!(reply, "direct");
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
        .register_extension(EP_ECHO, Echoer)
        .expect("matching contract");

    let request = RuntimeRequest {
        target: RemoteTarget::new(std::any::type_name::<Echoer>(), 1),
        trait_hash: <dyn Echo as ExtensionTrait>::HASH,
        abi_version: <dyn Echo as ExtensionTrait>::ABI_VERSION,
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
