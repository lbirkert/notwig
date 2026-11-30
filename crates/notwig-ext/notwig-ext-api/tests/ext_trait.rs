#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use std::sync::Arc;

use notwig_ext_api::{
    CoreExtensionRegistry, Extension, ExtensionContext, ExtensionError, ExtensionInstance,
    ExtensionPoint, ExtensionTrait, RemoteTarget, RpcTransport, SharedRpcTransport, block_on,
    notwig_ext_impl, notwig_ext_trait,
};

#[notwig_ext_trait("test.echo@1")]
pub trait Echo {
    async fn echo(&self, value: String) -> Result<String, ExtensionError>;
    async fn fail(&self, message: String) -> Result<(), ExtensionError>;
    async fn ping(&self) -> Result<u32, ExtensionError>;
}

const ECHO_POINT: ExtensionPoint<dyn Echo> = ExtensionPoint::typed("test.echo.point");
const ECHO_SINGLE_POINT: ExtensionPoint<dyn Echo> = ExtensionPoint::typed_single("test.echoer");

#[derive(Default)]
struct Echoer;

#[notwig_ext_trait("test.debug.echo@1")]
pub trait DebugEcho: std::fmt::Debug {
    async fn value(&self) -> Result<u32, ExtensionError>;
}

#[allow(
    clippy::unnecessary_wraps,
    clippy::unused_self,
    clippy::unused_async,
    clippy::unused_async_trait_impl
)]
#[notwig_ext_impl(Echo)]
impl Echoer {
    async fn echo(&self, value: String) -> Result<String, ExtensionError> {
        Ok(format!("echo:{value}"))
    }

    async fn fail(&self, message: String) -> Result<(), ExtensionError> {
        Err(ExtensionError::new(message))
    }

    async fn ping(&self) -> Result<u32, ExtensionError> {
        Ok(42)
    }
}

struct TestTransport {
    dispatcher: Arc<dyn EchoDispatcher>,
}

impl RpcTransport for TestTransport {
    fn invoke(
        &self,
        target: &RemoteTarget,
        trait_id: &'static str,
        method: &'static str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        assert_eq!(target.implementation_id, "test.echoer");
        assert_eq!(trait_id, EchoHandle::TRAIT_ID);
        assert!(EchoHandle::METHOD_IDS.contains(&method));
        let registry = CoreExtensionRegistry::new();
        let context = ExtensionContext::new(&registry);
        self.dispatcher
            .dispatch_extension(&context, method, payload)
    }
}

#[test]
fn registration_keeps_the_instance_inside_the_guest() {
    let mut extension = Extension::new();
    extension.register_extension(ECHO_POINT, Echoer).unwrap();
    let calls: Vec<_> = extension.extension_calls(ECHO_POINT.id()).collect();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1.trait_id(), EchoHandle::TRAIT_ID);
}

#[test]
fn registration_describes_the_compiled_trait() {
    let mut extension = Extension::new();
    extension.register_extension(ECHO_POINT, Echoer).unwrap();
    let typed = extension.typed_registrations();
    assert_eq!(typed.len(), 1);
    assert_eq!(typed[0].trait_id, EchoHandle::TRAIT_ID);
    assert_eq!(typed[0].implementation_id, "ext_trait::Echoer");
}

#[test]
fn registration_rejects_a_different_trait_id() {
    const MISMATCH_POINT: ExtensionPoint<dyn Echo> =
        ExtensionPoint::with_trait_id("test.echo.point", "test.echo@2");

    let mut extension = Extension::new();
    let result = extension.register_extension(MISMATCH_POINT, Echoer);
    assert!(result.is_err());
    assert!(extension.registration_error().is_some());
}

#[test]
fn generated_handle_round_trips_method_calls() {
    let transport: SharedRpcTransport = Arc::new(TestTransport {
        dispatcher: Arc::new(Echoer),
    });
    let handle = EchoHandle::new(transport, RemoteTarget::new("test.echoer", 7));
    let registry = CoreExtensionRegistry::new();
    assert_eq!(block_on(handle.echo("hi".into())).unwrap(), "echo:hi");
    let scheduler_context = ExtensionContext::with_scheduler(
        &registry,
        Arc::new(TestTransport {
            dispatcher: Arc::new(Echoer),
        }),
        7,
    );
    assert_eq!(
        block_on(
            scheduler_context
                .get_extension_handle(ECHO_SINGLE_POINT)
                .echo("ctx".into()),
        )
        .unwrap(),
        "echo:ctx"
    );
    let debug_handle = DebugEchoHandle::new(
        Arc::new(TestTransport {
            dispatcher: Arc::new(Echoer),
        }),
        RemoteTarget::new("test.debug", 1),
    );
    assert!(format!("{debug_handle:?}").contains("DebugEchoHandle"));
    assert_eq!(
        block_on(handle.fail("nope".into())).unwrap_err(),
        ExtensionError::new("nope")
    );
    assert_eq!(block_on(handle.ping()).unwrap(), 42);
}

#[test]
fn generated_interface_bridge_creates_handles_and_processes_calls() {
    let transport: SharedRpcTransport = Arc::new(TestTransport {
        dispatcher: Arc::new(Echoer),
    });
    let handle =
        <dyn Echo as ExtensionTrait>::create_handle(transport, RemoteTarget::new("test.echoer", 7));
    let registry = CoreExtensionRegistry::new();
    let context = ExtensionContext::new(&registry);
    assert_eq!(<dyn Echo as ExtensionTrait>::TRAIT_ID, EchoHandle::TRAIT_ID);
    assert_eq!(block_on(handle.echo("hi".into())).unwrap(), "echo:hi");

    let request = EchoRequest::echo {
        value: "direct".into(),
    };
    let payload = notwig_ext_api::bitcode::serialize(&request).unwrap();
    let call = Echoer;
    let response =
        <Echoer as ExtensionInstance<dyn Echo>>::process(&call, &context, "echo", &payload)
            .unwrap();
    let response: EchoResponse =
        notwig_ext_api::bitcode::deserialize::<EchoResponse>(&response).unwrap();
    assert!(matches!(response, EchoResponse::echo(Ok(value)) if value == "echo:direct"));
}
