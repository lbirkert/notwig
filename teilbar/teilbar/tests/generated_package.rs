use std::fs;

use teilbar::teilbar_ext::{
    ExtensionError, ExtensionPackConfig, ExtensionPoint, RuntimeRequest, bitcode, teilbar_ext_point,
};
use teilbar::{Runtime, RuntimeConfig};
use teilbar_container::install_pack_zip_bytes;
use teilbar_ext_macros::teilbar_ext_trait;

#[teilbar_ext_point(PACK, Greeter, count = 1)]
pub struct GreeterEp;

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "com.example.hello",
    name: "Hello",
    author: "example",
};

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
    let builder =
        teilbar_container::add_directory(Runtime::builder(RuntimeConfig::default()), root.path())
            .unwrap();
    let host = builder.build().unwrap();
    assert_eq!(host.infos().len(), 1);
    assert_eq!(
        host.infos()[0].status,
        teilbar::teilbar_ext::PackStatus::Loaded
    );

    let assets = teilbar::teilbar_ui::default_assets(1.0);
    let asset_bytes = bitcode::serialize(&assets).expect("encode UI assets");
    host.update_assets(&asset_bytes)
        .expect("extension accepts UI assets");

    let target = host
        .targets(
            &<GreeterEp as ExtensionPoint>::id(),
            <GreeterEp as ExtensionPoint>::HASH,
            0,
        )
        .into_iter()
        .next()
        .expect("registered greeter target");
    let request = RuntimeRequest {
        target,
        trait_hash: <GreeterEp as ExtensionPoint>::HASH,
        abi_version: 0,
        method: "greet".into(),
        payload: bitcode::serialize(&GreeterRequest::greet {
            name: "Teilbar".into(),
        })
        .unwrap(),
    };
    let reply = host
        .start_root(host.infos()[0].key, request)
        .expect("extension call");
    let response: GreeterResponse = bitcode::deserialize(&reply).unwrap();
    let GreeterResponse::greet(result) = response;
    assert_eq!(result.unwrap(), "Hello, Teilbar!");
}
