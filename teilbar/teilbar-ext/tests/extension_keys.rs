use std::sync::Arc;

use teilbar_ext::{
    Extension, ExtensionContext, ExtensionError, ExtensionPackConfig, ExtensionPlatform,
    StateStore, teilbar_ext_key, teilbar_ext_trait,
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.keys",
    name: "Test Keys",
    author: "test",
};

#[teilbar_ext_trait]
pub trait Greeter {
    fn greet(&self) -> Result<String, ExtensionError>;
}

#[teilbar_ext_key(Greeter)]
pub struct GreeterKey<'a>(&'a str);

pub struct Hello;
impl Greeter for Hello {
    fn greet(&self) -> Result<String, ExtensionError> {
        Ok("hello".into())
    }
}

pub struct Bye;
impl Greeter for Bye {
    fn greet(&self) -> Result<String, ExtensionError> {
        Ok("bye".into())
    }
}

pub struct Keyed(String);
impl Greeter for Keyed {
    fn greet(&self) -> Result<String, ExtensionError> {
        Ok(self.0.clone())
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
fn keys_select_individual_extensions() {
    let mut extension = Extension::new();
    extension
        .register_extension(GreeterKey("greet.hello"), Arc::new(Hello))
        .expect("first key");
    extension
        .register_extension(GreeterKey("greet.bye"), Arc::new(Bye))
        .expect("second key");
    let extension = Arc::new(extension);
    let cx = context(&extension);

    let hello = cx
        .extension(GreeterKey("greet.hello"))
        .greet()
        .expect("hello call");
    assert_eq!(hello, "hello");
    let bye = cx
        .extension(GreeterKey("greet.bye"))
        .greet()
        .expect("bye call");
    assert_eq!(bye, "bye");
}

#[test]
fn keys_enumerate_in_hash_order() {
    let keys = ["greet.hello", "greet.bye", "greet.other"];
    let mut extension = Extension::new();
    for key in keys {
        extension
            .register_extension(GreeterKey(key), Arc::new(Keyed(key.into())))
            .expect("key");
    }
    let extension = Arc::new(extension);
    let cx = context(&extension);
    let handles = cx.extensions(GreeterKey(""));
    assert_eq!(handles.len(), 3);
    let actual = handles
        .iter()
        .map(|handle| handle.greet().expect("greet"))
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
        .register_extension(GreeterKey("greet.hello"), Arc::new(Hello))
        .expect("first key");
    assert!(
        extension
            .register_extension(GreeterKey("greet.hello"), Arc::new(Bye))
            .is_err()
    );
}
