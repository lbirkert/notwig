#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use notwig_ext_api::{
    Cx, Extension, ExtensionError, ExtensionPoint, ExtensionTrait, HostCalls, RemoteTarget,
    RuntimeRequest, TaskPoll, bitcode, notwig_ext_impl, notwig_ext_trait,
};

#[notwig_ext_trait]
pub trait Callee {
    async fn value(&self) -> Result<String, ExtensionError>;
}

#[notwig_ext_trait]
pub trait Caller {
    async fn run(&self) -> Result<String, ExtensionError>;
}

#[notwig_ext_trait]
pub trait BatchCaller {
    async fn count(&self) -> Result<usize, ExtensionError>;
}

const EP_CALLEE: ExtensionPoint<dyn Callee> = ExtensionPoint::typed("test.callee");
const EP_CALLER: ExtensionPoint<dyn Caller> = ExtensionPoint::typed("test.caller");
const EP_BATCH_CALLER: ExtensionPoint<dyn BatchCaller> = ExtensionPoint::typed("test.batch_caller");

#[derive(Default)]
struct CallerImpl;

#[notwig_ext_impl(Caller)]
impl CallerImpl {
    async fn run(&self, cx: &Cx) -> Result<String, ExtensionError> {
        cx.get_extension(EP_CALLEE).value().await
    }
}

#[derive(Default)]
struct BatchCallerImpl;

#[notwig_ext_impl(BatchCaller)]
impl BatchCallerImpl {
    async fn count(&self, cx: &Cx) -> Result<usize, ExtensionError> {
        Ok(cx.get_extensions(EP_CALLEE)?.len())
    }
}

type CallRecord = (u64, RemoteTarget, u64, u32, &'static str);

#[derive(Default)]
struct FakeCalls {
    calls: Mutex<Vec<CallRecord>>,
    targets: Vec<RemoteTarget>,
    next: AtomicU64,
}

impl HostCalls for FakeCalls {
    fn call_start(
        &self,
        caller: u64,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        _payload: &[u8],
    ) -> Result<u64, ExtensionError> {
        let call = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((caller, target.clone(), trait_hash, abi_version, method));
        Ok(call)
    }

    fn call_poll(&self, _call: u64) -> TaskPoll {
        let response = CalleeResponse::value(Ok("callee".into()));
        TaskPoll::Ready(bitcode::serialize(&response).expect("encode callee response"))
    }

    fn targets(
        &self,
        _point_id: &str,
        _trait_hash: u64,
        _abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        Ok(self.targets.clone())
    }
}

fn request<T: ExtensionTrait + ?Sized>(
    _point: ExtensionPoint<T>,
    implementation: &str,
    method: &str,
    payload: Vec<u8>,
) -> RuntimeRequest {
    RuntimeRequest {
        target: RemoteTarget::new(implementation, 1),
        trait_hash: <T as ExtensionTrait>::HASH,
        abi_version: <T as ExtensionTrait>::ABI_VERSION,
        method: method.to_owned(),
        payload,
    }
}

fn register_caller(extension: &mut Extension, caller: CallerImpl) {
    extension.register_extension(EP_CALLER, caller).unwrap();
}

#[test]
fn guest_task_calls_another_extension_through_host_calls() {
    let calls = Arc::new(FakeCalls::default());
    let mut extension = Extension::new();
    extension.set_host_calls(calls.clone());
    register_caller(&mut extension, CallerImpl);

    let payload = bitcode::serialize(&CallerRequest::run).expect("encode request");
    let request = request(
        EP_CALLER,
        std::any::type_name::<CallerImpl>(),
        "run",
        payload,
    );
    let task = extension.start_task(7, &request).expect("start caller");

    assert_eq!(extension.poll_task(task), TaskPoll::Pending);

    let TaskPoll::Ready(reply) = extension.poll_task(task) else {
        panic!("caller should complete after the host call reply");
    };
    let response: CallerResponse = bitcode::deserialize(&reply).expect("decode caller response");
    let CallerResponse::run(result) = response;
    assert_eq!(result.expect("caller result"), "callee");

    let calls = calls
        .calls
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert_eq!(calls.len(), 1);
    let (caller, target, hash, abi, method) = &calls[0];
    assert_eq!(*caller, 7);
    assert_eq!(target.implementation_id, EP_CALLEE.id());
    assert_eq!(*hash, <dyn Callee as ExtensionTrait>::HASH);
    assert_eq!(*abi, <dyn Callee as ExtensionTrait>::ABI_VERSION);
    assert_eq!(*method, "value");
}

#[test]
fn guest_get_extensions_uses_host_targets() {
    let calls = Arc::new(FakeCalls {
        targets: vec![RemoteTarget::new("one", 1), RemoteTarget::new("two", 1)],
        ..Default::default()
    });
    let mut extension = Extension::new();
    extension.set_host_calls(calls);
    extension
        .register_extension(EP_BATCH_CALLER, BatchCallerImpl)
        .unwrap();

    let payload = bitcode::serialize(&BatchCallerRequest::count).expect("encode request");
    let request = request(
        EP_BATCH_CALLER,
        std::any::type_name::<BatchCallerImpl>(),
        "count",
        payload,
    );
    let task = extension
        .start_task(1, &request)
        .expect("start batch caller");
    let TaskPoll::Ready(reply) = extension.poll_task(task) else {
        panic!("batch caller should complete immediately");
    };
    let response: BatchCallerResponse =
        bitcode::deserialize(&reply).expect("decode batch response");
    let BatchCallerResponse::count(result) = response;
    assert_eq!(result.expect("batch result"), 2);
}

#[test]
fn missing_implementation_is_an_error() {
    let extension = Extension::new();
    let request = request(EP_CALLER, "missing", "run", Vec::new());
    assert!(extension.start_task(1, &request).is_err());
}
