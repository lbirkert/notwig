#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

use teilbar_ext::{
    Extension, ExtensionError, ExtensionPackConfig, teilbar_ext_key, teilbar_ext_trait,
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.keys",
    name: "Test Keys",
    author: "test",
};

#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self) -> Result<String, ExtensionError>;
}

#[teilbar_ext_key(Greeter)]
pub struct GreeterKey<'a>(&'a str);

pub struct Hello;
impl Greeter for Hello {
    async fn greet(&self) -> Result<String, ExtensionError> {
        Ok("hello".into())
    }
}

pub struct Bye;
impl Greeter for Bye {
    async fn greet(&self) -> Result<String, ExtensionError> {
        Ok("bye".into())
    }
}

pub struct Keyed(String);
impl Greeter for Keyed {
    async fn greet(&self) -> Result<String, ExtensionError> {
        Ok(self.0.clone())
    }
}

#[test]
fn keys_select_individual_extensions() {
    let mut extension = Extension::new();
    extension
        .register_extension(GreeterKey("greet.hello"), Hello)
        .expect("first key");
    extension
        .register_extension(GreeterKey("greet.bye"), Bye)
        .expect("second key");
    let extension = extension.into_shared();
    let cx = extension.root_cx(
        std::sync::Arc::new(teilbar_ext::LocalRuntimeCalls::default()),
        1,
    );

    let hello =
        teilbar_ext::block_on(cx.extension(GreeterKey("greet.hello")).greet()).expect("hello call");
    assert_eq!(hello, "hello");
    let bye =
        teilbar_ext::block_on(cx.extension(GreeterKey("greet.bye")).greet()).expect("bye call");
    assert_eq!(bye, "bye");
}

#[test]
fn keys_enumerate_in_hash_order() {
    let keys = ["greet.hello", "greet.bye", "greet.other"];
    let mut extension = Extension::new();
    for key in keys {
        extension
            .register_extension(GreeterKey(key), Keyed(key.into()))
            .expect("key");
    }
    let extension = extension.into_shared();
    let cx = extension.root_cx(
        std::sync::Arc::new(teilbar_ext::LocalRuntimeCalls::default()),
        1,
    );

    let handles = cx.extensions::<GreeterKey<'_>>().expect("all greeters");
    assert_eq!(handles.len(), 3);
    let actual = handles
        .into_iter()
        .map(|handle| teilbar_ext::block_on(handle.greet()).expect("greet"))
        .collect::<Vec<_>>();

    let mut expected = keys
        .into_iter()
        .map(|key| {
            (
                teilbar_ext::extension_key_target(
                    key,
                    <GreeterKey<'_> as teilbar_ext::ExtensionPoint>::HASH,
                ),
                key,
            )
        })
        .collect::<Vec<_>>();
    expected.sort_by(|left, right| left.0.cmp(&right.0));
    let expected = expected
        .into_iter()
        .map(|(_, key)| key.to_owned())
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

#[test]
fn duplicate_keys_are_rejected() {
    let mut extension = Extension::new();
    extension
        .register_extension(GreeterKey("greet.hello"), Hello)
        .expect("first key");
    assert!(
        extension
            .register_extension(GreeterKey("greet.hello"), Bye)
            .is_err()
    );
}
