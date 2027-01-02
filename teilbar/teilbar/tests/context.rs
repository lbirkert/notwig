use std::sync::Arc;

use teilbar::{
    Runtime, RuntimeConfig,
    teilbar_ext::{
        DeviceExtension, ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig,
        ExtensionPoint, teilbar_ext_key, teilbar_ext_pack,
    },
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

pub trait Greeter {
    fn greet(&self, name: String) -> Result<String, ExtensionError>;
}

#[teilbar_ext_key(Greeter)]
pub struct GreeterKey;

pub struct Hello;
impl Greeter for Hello {
    fn greet(&self, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}!"))
    }
}

pub trait Wrapper {
    fn wrap(&self, cx: &ExtensionContext, name: String) -> Result<String, ExtensionError>;
}

#[teilbar_ext_key(Wrapper)]
pub struct WrapperKey;

pub struct WrapperImpl;
impl Wrapper for WrapperImpl {
    fn wrap(&self, cx: &ExtensionContext, name: String) -> Result<String, ExtensionError> {
        let greeting = cx.extension(GreeterKey).greet(name)?;
        Ok(format!("[{greeting}]"))
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.adds(GreeterKey, || Arc::new(Hello));
    pack.adds(WrapperKey, || Arc::new(WrapperImpl));
}

#[test]
fn root_context_calls_internal_extensions_directly() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

    let reply = runtime
        .context()
        .extension(GreeterKey)
        .greet("Ada".into())
        .expect("internal call");
    assert_eq!(reply, "Hello, Ada!");
}

#[test]
fn root_context_sees_loaded_points() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("runtime");
    assert!(
        runtime
            .points()
            .iter()
            .any(|point| point.id == <GreeterKey as ExtensionPoint>::id())
    );
}

#[test]
fn internal_extension_can_call_another_internal_extension() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

    let cx = runtime.context();
    let reply = cx
        .extension(WrapperKey)
        .wrap(&cx, "Ada".into())
        .expect("nested internal call");
    assert_eq!(reply, "[Hello, Ada!]");
}

#[test]
fn double_define_is_rejected() {
    let result = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .add_internal(PACK, build)
        .build();
    let Err(error) = result else {
        panic!("double define accepted");
    };
    assert!(
        error.to_string().contains("defined more than once"),
        "{error}"
    );
}

struct TestDevice;

impl DeviceExtension for TestDevice {
    fn descriptor(&self) -> Vec<u8> {
        b"test-device".to_vec()
    }

    fn prepare(&mut self, _sample_rate: u32, _block_size: u32) -> Result<(), ExtensionError> {
        Ok(())
    }

    fn latency(&self) -> u32 {
        0
    }

    fn set_param(&mut self, _id: u64, _value: f32) -> Result<(), ExtensionError> {
        Ok(())
    }

    fn process(
        &mut self,
        _frames: u32,
        _channels: u32,
        _samples: &mut [f32],
        _events: &[u8],
        _sample_position: u64,
    ) -> Result<(), ExtensionError> {
        Ok(())
    }
}

struct FrameCounter(u32);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PackCounter(u32);

trait StateReader {
    fn read(&self, cx: &ExtensionContext) -> Result<Option<u32>, ExtensionError>;
}

#[teilbar_ext_key(StateReader)]
struct StateReaderKey;

trait PackStateMutator {
    fn bump(&self, cx: &ExtensionContext) -> Result<u32, ExtensionError>;
}

#[teilbar_ext_key(PackStateMutator)]
struct PackStateMutatorKey;

struct Reader;
impl StateReader for Reader {
    fn read(&self, cx: &ExtensionContext) -> Result<Option<u32>, ExtensionError> {
        Ok(cx.state::<FrameCounter>().map(|counter| counter.0))
    }
}

struct Bumper;
impl PackStateMutator for Bumper {
    fn bump(&self, cx: &ExtensionContext) -> Result<u32, ExtensionError> {
        let mut counter = cx
            .state::<PackCounter>()
            .ok_or_else(|| ExtensionError::new("pack state is not registered"))?;
        counter.0 += 1;
        Ok(counter.0)
    }
}

#[test]
fn runtime_publishes_state_to_extensions() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .with_state(FrameCounter(7))
        .add_internal(PACK, |pack| {
            pack.adds(StateReaderKey, || Arc::new(Reader));
        })
        .build()
        .expect("runtime");

    let cx = runtime.context();
    assert_eq!(cx.state::<FrameCounter>().map(|c| c.0), Some(7));
    let reader = cx.extension(StateReaderKey);
    assert_eq!(reader.read(&cx).expect("read"), Some(7));

    runtime.shared_state().set(FrameCounter(11));
    let cx = runtime.context();
    let reader = cx.extension(StateReaderKey);
    assert_eq!(reader.read(&cx).expect("read"), Some(11));
}

#[test]
fn packs_can_declare_and_mutate_shared_state() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, |pack| {
            pack.defines_state::<PackCounter>();
            pack.adds(PackStateMutatorKey, || Arc::new(Bumper));
        })
        .build()
        .expect("runtime");

    let cx = runtime.context();
    let mutator = cx.extension(PackStateMutatorKey);
    assert_eq!(mutator.bump(&cx).expect("bump"), 1);
    assert_eq!(mutator.bump(&cx).expect("bump"), 2);
    assert_eq!(
        runtime.shared_state().with_mut::<PackCounter, _>(|c| c.0),
        Some(2)
    );
}

#[test]
fn runtime_publishes_devices() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, |pack| {
            pack.adds_device("test.device", b"test-device".to_vec(), || {
                Box::new(TestDevice)
            });
        })
        .build()
        .expect("runtime");

    assert!(runtime.devices().iter().any(|d| d.type_id == "test.device"));
    assert!(runtime.device_instance("test.device").is_some());
}
