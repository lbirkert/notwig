use std::collections::{BTreeMap, VecDeque};

use notwig_ext::scheduler::{CallId, CallSink, ExtensionRuntime, HostExtension, TaskId, TaskPoll};
use notwig_ext_api::{ExtensionError, RemoteTarget, RuntimeRequest};

#[derive(Clone)]
enum Spec {
    Ready(&'static str),
    Error(&'static str),
    PendingWithoutCall,
    Call {
        target: String,
        request: RuntimeRequest,
    },
}

struct TestTask {
    spec: Spec,
    host_task: TaskId,
    call: Option<CallId>,
}

struct TestHost {
    specs: BTreeMap<String, VecDeque<Spec>>,
    tasks: BTreeMap<u64, TestTask>,
    next: u64,
}

impl TestHost {
    fn new(specs: BTreeMap<String, Vec<Spec>>) -> Self {
        Self {
            specs: specs
                .into_iter()
                .map(|(name, specs)| (name, specs.into()))
                .collect(),
            tasks: BTreeMap::new(),
            next: 0,
        }
    }
}

impl HostExtension for TestHost {
    fn start_task(
        &mut self,
        extension: &str,
        host_task: TaskId,
        _request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let spec = self
            .specs
            .get_mut(extension)
            .and_then(|specs| {
                if specs.len() > 1 {
                    specs.pop_front()
                } else {
                    specs.front().cloned()
                }
            })
            .ok_or_else(|| ExtensionError::new(format!("unknown extension `{extension}`")))?;
        let id = self.next;
        self.next += 1;
        self.tasks.insert(
            id,
            TestTask {
                spec,
                host_task,
                call: None,
            },
        );
        Ok(id)
    }

    fn poll_task(
        &mut self,
        _extension: &str,
        guest_task: u64,
        calls: &mut dyn CallSink,
    ) -> TaskPoll {
        let Some(task) = self.tasks.get_mut(&guest_task) else {
            return TaskPoll::Error(ExtensionError::new("missing test task"));
        };
        let spec = task.spec.clone();
        match spec {
            Spec::Ready(bytes) => TaskPoll::Ready(bytes.as_bytes().to_vec()),
            Spec::Error(message) => TaskPoll::Error(ExtensionError::new(message)),
            Spec::PendingWithoutCall => TaskPoll::Pending,
            Spec::Call { target, request } => {
                if let Some(call) = task.call {
                    match calls.take_reply(call) {
                        Some(Ok(bytes)) => TaskPoll::Ready(bytes),
                        Some(Err(error)) => TaskPoll::Error(error),
                        None => TaskPoll::Pending,
                    }
                } else {
                    let call = calls.enqueue(task.host_task, &target, request);
                    task.call = Some(call);
                    TaskPoll::Pending
                }
            }
        }
    }

    fn release_task(&mut self, _extension: &str, guest_task: u64) {
        self.tasks.remove(&guest_task);
    }
}

fn request(method: &str) -> RuntimeRequest {
    RuntimeRequest {
        target: RemoteTarget::new("test-implementation", 1),
        trait_hash: 1,
        abi_version: notwig_ext_api::ABI_VERSION,
        method: method.to_owned(),
        payload: Vec::new(),
    }
}

fn call(target: &str, method: &str) -> Spec {
    Spec::Call {
        target: target.to_owned(),
        request: request(method),
    }
}

fn specs(entries: &[(&str, Vec<Spec>)]) -> BTreeMap<String, Vec<Spec>> {
    entries
        .iter()
        .map(|(name, specs)| ((*name).to_owned(), specs.clone()))
        .collect()
}

fn runtime(entries: &[(&str, Vec<Spec>)]) -> ExtensionRuntime<TestHost> {
    ExtensionRuntime::new(TestHost::new(specs(entries)))
}

fn reply(value: Result<Vec<u8>, ExtensionError>) -> String {
    String::from_utf8(value.expect("root reply")).expect("utf8")
}

#[test]
fn root_ready() {
    let mut runtime = runtime(&[("a", vec![Spec::Ready("a")])]);
    assert_eq!(reply(runtime.start_root("a", request("run"))), "a");
    assert_eq!(runtime.stack(), []);
}

#[test]
fn immediate_callee() {
    let mut runtime = runtime(&[("a", vec![call("b", "run")]), ("b", vec![Spec::Ready("b")])]);
    assert_eq!(reply(runtime.start_root("a", request("run"))), "b");
    assert_eq!(runtime.stack(), []);
}

#[test]
fn nested_chain() {
    let mut runtime = runtime(&[
        ("a", vec![call("b", "run")]),
        ("b", vec![call("c", "run")]),
        ("c", vec![Spec::Ready("c")]),
    ]);
    assert_eq!(reply(runtime.start_root("a", request("run"))), "c");
    assert_eq!(runtime.stack(), []);
}

#[test]
fn error_unwinds() {
    let mut runtime = runtime(&[
        ("a", vec![call("b", "run")]),
        ("b", vec![Spec::Error("boom")]),
    ]);
    let error = runtime
        .start_root("a", request("run"))
        .expect_err("root error");
    assert_eq!(error.message, "boom");
    assert_eq!(runtime.stack(), []);
}

#[test]
fn pending_without_call_is_an_error() {
    let mut runtime = runtime(&[("a", vec![Spec::PendingWithoutCall])]);
    let error = runtime
        .start_root("a", request("run"))
        .expect_err("invariant error");
    assert!(error.message.contains("without enqueuing a call"));
    assert_eq!(runtime.stack(), []);
}

#[test]
fn unknown_target_unwinds() {
    let mut runtime = runtime(&[("a", vec![call("missing", "run")])]);
    let error = runtime
        .start_root("a", request("run"))
        .expect_err("unknown target");
    assert!(error.message.contains("unknown extension"));
    assert_eq!(runtime.stack(), []);
}

#[test]
fn reentrant_same_extension() {
    let mut runtime = runtime(&[
        ("a", vec![call("b", "run"), Spec::Ready("a2")]),
        ("b", vec![call("a", "run")]),
    ]);
    assert_eq!(reply(runtime.start_root("a", request("run"))), "a2");
    assert_eq!(runtime.stack(), []);
}
