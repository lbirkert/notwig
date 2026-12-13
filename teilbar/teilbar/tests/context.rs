#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use teilbar::{
    Runtime, RuntimeConfig,
    teilbar_ext::{
        DeviceExtension, ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig,
        ExtensionPoint, teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
    },
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.pack",
    name: "Test Pack",
    author: "test",
};

#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, name: String) -> Result<String, ExtensionError>;
}

#[teilbar_ext_point(PACK, Greeter, count = 1)]
pub struct GreeterPoint;

pub struct Hello;
impl Greeter for Hello {
    async fn greet(&self, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}!"))
    }
}

#[teilbar_ext_trait]
pub trait Wrapper {
    async fn wrap(&self, cx: &ExtensionContext, name: String) -> Result<String, ExtensionError>;
}

#[teilbar_ext_point(PACK, Wrapper, count = 1)]
pub struct WrapperEp;

pub struct WrapperImpl;
impl Wrapper for WrapperImpl {
    async fn wrap(&self, cx: &ExtensionContext, name: String) -> Result<String, ExtensionError> {
        let greeting = cx.extension(GreeterPoint).greet(name).await?;
        Ok(format!("[{greeting}]"))
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.defines(GreeterPoint);
    pack.defines(WrapperEp);
    pack.adds(GreeterPoint, || Hello);
    pack.adds(WrapperEp, || WrapperImpl);
}

#[test]
fn root_context_calls_internal_extensions_directly() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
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
        .add_internal(PACK, build)
        .build()
        .expect("runtime");
    assert!(
        runtime
            .points()
            .iter()
            .any(|point| point.id == <GreeterPoint as ExtensionPoint>::id())
    );
}

#[test]
fn internal_extension_can_call_another_internal_extension() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("runtime");

    let cx = runtime.context();
    let call = cx.extension(WrapperEp).wrap("Ada".into());
    let reply = runtime.block_on(call).expect("nested internal call");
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

#[test]
fn internal_device_is_registered() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, |pack| {
            pack.adds_device("test.device", b"test-device".to_vec(), || {
                Box::new(TestDevice)
            });
        })
        .build()
        .expect("runtime");

    let descriptors = runtime.devices();
    assert_eq!(descriptors.len(), 1);
    assert_eq!(descriptors[0].type_id, "test.device");
    assert_eq!(descriptors[0].descriptor, b"test-device");
    assert!(runtime.device_instance("test.device").is_some());
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct FrameCounter(u32);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PackCounter(u32);

#[teilbar_ext_trait]
trait StateReader {
    async fn read(&self, cx: &ExtensionContext) -> Result<Option<u32>, ExtensionError>;
}

#[teilbar_ext_point(PACK, StateReader, count = 1)]
struct StateReaderPoint;

#[teilbar_ext_trait]
trait PackStateMutator {
    async fn bump(&self, cx: &ExtensionContext) -> Result<u32, ExtensionError>;
}

#[teilbar_ext_point(PACK, PackStateMutator, count = 1)]
struct PackStateMutatorPoint;

struct Reader;
impl StateReader for Reader {
    async fn read(&self, cx: &ExtensionContext) -> Result<Option<u32>, ExtensionError> {
        Ok(cx.state::<FrameCounter>().map(|counter| counter.0))
    }
}

struct Bumper;
impl PackStateMutator for Bumper {
    async fn bump(&self, cx: &ExtensionContext) -> Result<u32, ExtensionError> {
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
            pack.defines(StateReaderPoint);
            pack.adds(StateReaderPoint, || Reader);
        })
        .build()
        .expect("runtime");

    let cx = runtime.context();
    assert_eq!(cx.state::<FrameCounter>().map(|c| c.0), Some(7));
    let reader = cx.extension(StateReaderPoint);
    assert_eq!(runtime.block_on(reader.read()).expect("read"), Some(7));

    // Hosts can replace state for the next frame.
    runtime.shared_state().set(FrameCounter(11));
    let cx = runtime.context();
    let reader = cx.extension(StateReaderPoint);
    assert_eq!(runtime.block_on(reader.read()).expect("read"), Some(11));
}

#[test]
fn packs_can_declare_and_mutate_shared_state() {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, |pack| {
            pack.defines_state::<PackCounter>();
            pack.defines(PackStateMutatorPoint);
            pack.adds(PackStateMutatorPoint, || Bumper);
        })
        .build()
        .expect("runtime");

    let mutator = runtime.context().extension(PackStateMutatorPoint);
    assert_eq!(runtime.block_on(mutator.bump()).expect("bump"), 1);
    assert_eq!(runtime.block_on(mutator.bump()).expect("bump"), 2);
    assert_eq!(
        runtime.shared_state().with_mut::<PackCounter, _>(|c| c.0),
        Some(2)
    );
}
