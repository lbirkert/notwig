use std::fs;

use teilbar::teilbar_ext::{ExtensionError, ExtensionTrait, RuntimeRequest, bitcode};
use teilbar::{ExtensionHost, HostConfig, install_pack_zip_bytes};
use teilbar_ext_macros::teilbar_ext_trait;

pub const EP_GREETER: teilbar::teilbar_ext::ExtensionPoint<dyn GreeterDispatch> =
    teilbar::teilbar_ext::ExtensionPoint::typed_single("com.example.teilbar-hello.greeter");

#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, name: String) -> Result<String, ExtensionError>;
}

#[test]
fn greets_from_a_generated_package() {
    let Ok(pack) = std::env::var("TEILBAR_HELLO_PACKAGE") else {
        return;
    };
    let root = tempfile::tempdir().unwrap();
    let bytes = fs::read(pack).unwrap();
    install_pack_zip_bytes(root.path(), &bytes, None).unwrap();
    let host = ExtensionHost::load(root.path(), &HostConfig::default()).unwrap();
    assert_eq!(host.infos().len(), 1);
    assert_eq!(
        host.infos()[0].status,
        teilbar::teilbar_ext::PackStatus::Loaded
    );

    let assets = teilbar::teilbar_ui::default_assets(1.0);
    host.update_ui_assets(&assets)
        .expect("extension accepts UI assets");

    let target = host
        .targets(
            EP_GREETER.id(),
            <dyn GreeterDispatch as ExtensionTrait>::HASH,
            0,
        )
        .into_iter()
        .next()
        .expect("registered greeter target");
    let request = RuntimeRequest {
        target,
        trait_hash: <dyn GreeterDispatch as ExtensionTrait>::HASH,
        abi_version: 0,
        method: "greet".into(),
        payload: bitcode::serialize(&GreeterRequest::greet {
            name: "Teilbar".into(),
        })
        .unwrap(),
    };
    let reply = host
        .start_root("com.example.teilbar-hello", request)
        .expect("extension call");
    let response: GreeterResponse = bitcode::deserialize(&reply).unwrap();
    let GreeterResponse::greet(result) = response;
    assert_eq!(result.unwrap(), "Hello, Teilbar!");
}
