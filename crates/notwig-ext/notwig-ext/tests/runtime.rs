#![cfg(feature = "native")]
#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

use std::sync::Arc;

use notwig_ext::{ExtensionRuntime, RuntimeDispatch, RuntimeRouter};
use notwig_ext_api::{
    ExtensionContext, ExtensionError, RemoteTarget, RuntimeRequest, RuntimeResponse,
    SharedRpcTransport, block_on, notwig_ext_impl, notwig_ext_trait,
};

#[notwig_ext_trait("test.runtime.echo@1")]
pub trait Echo {
    async fn call(&self, route: Vec<String>) -> Result<String, ExtensionError>;
}

struct Node {
    id: String,
    transport: SharedRpcTransport,
}

impl Node {
    fn new(id: impl Into<String>, transport: SharedRpcTransport) -> Self {
        Self {
            id: id.into(),
            transport,
        }
    }
}

#[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
#[notwig_ext_impl(Echo)]
impl Node {
    async fn call(&self, mut route: Vec<String>) -> Result<String, ExtensionError> {
        if route.is_empty() {
            return Ok(self.id.clone());
        }
        let target = route.remove(0);
        let handle = EchoHandle::new(self.transport.clone(), RemoteTarget::new(target, 1));
        handle.call(route).await
    }
}

impl RuntimeDispatch for Node {
    fn invoke(&self, request: &RuntimeRequest) -> RuntimeResponse {
        let context =
            ExtensionContext::with_transport(self.transport.clone(), request.target.generation);
        RuntimeResponse::from(self.dispatch_extension(&context, &request.method, &request.payload))
    }
}

fn router() -> (Arc<RuntimeRouter>, SharedRpcTransport) {
    let router = Arc::new(RuntimeRouter::new());
    let transport = router.transport();
    (router, transport)
}

fn spawn_node(
    router: &Arc<RuntimeRouter>,
    transport: &SharedRpcTransport,
    id: &str,
) -> ExtensionRuntime {
    let runtime = ExtensionRuntime::spawn(id, {
        let transport = transport.clone();
        let id = id.to_owned();
        move || Node::new(id, transport)
    });
    router.register(id, runtime.shared());
    runtime
}

#[test]
fn self_call_is_pumped() {
    let (router, transport) = router();
    let _runtime = spawn_node(&router, &transport, "a");
    let handle = EchoHandle::new(transport, RemoteTarget::new("a", 1));
    assert_eq!(block_on(handle.call(vec!["a".into()])).unwrap(), "a");
}

#[test]
fn call_cycle_is_pumped() {
    let (router, transport) = router();
    let _a = spawn_node(&router, &transport, "a");
    let _b = spawn_node(&router, &transport, "b");
    let handle = EchoHandle::new(transport, RemoteTarget::new("a", 1));
    assert_eq!(
        block_on(handle.call(vec!["b".into(), "a".into()])).unwrap(),
        "a"
    );
}
