#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use notwig_ext_api::{
    Cx, ErasedExtensionInstance, ExtensionContext, ExtensionError, ExtensionInstance, RemoteTarget,
    RunOutcome, RuntimeRequest, Task, TaskDispatch, TaskId, TaskReply, TaskRuntime, block_on,
    notwig_ext_impl, notwig_ext_trait,
};

#[notwig_ext_trait]
pub trait EchoTasks {
    async fn name(&self) -> Result<String, ExtensionError>;

    async fn echo(&self, values: Vec<String>, delay: u32) -> Result<String, ExtensionError>;

    async fn block(&self) -> Result<String, ExtensionError>;
}

struct Node {
    id: String,
    order: Arc<Mutex<Vec<String>>>,
}

#[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
#[notwig_ext_impl(EchoTasks)]
impl Node {
    #[allow(clippy::unnecessary_wraps)]
    async fn name(&self) -> Result<String, ExtensionError> {
        Ok(self.id.clone())
    }

    async fn echo(
        &self,
        cx: &Cx,
        values: Vec<String>,
        delay: u32,
    ) -> Result<String, ExtensionError> {
        self.order
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(self.id.clone());
        for _ in 0..delay {
            cx.yield_now().await;
        }
        let mut values = values;
        if values.is_empty() {
            return Ok(self.id.clone());
        }
        let next = values.remove(0);
        let handle = EchoTasksHandle::new(cx.runtime().transport(), RemoteTarget::new(next, 0));
        handle.echo(values, 0).await
    }

    async fn block(&self, cx: &Cx) -> Result<String, ExtensionError> {
        loop {
            cx.yield_now().await;
        }
    }
}

struct Registry {
    nodes: BTreeMap<String, Arc<dyn ErasedExtensionInstance>>,
}

impl Registry {
    fn new(ids: &[&str]) -> Self {
        let order = Arc::new(Mutex::new(Vec::new()));
        let nodes = ids
            .iter()
            .map(|id| {
                let node = Node {
                    id: (*id).to_owned(),
                    order: Arc::clone(&order),
                };
                let erased: Arc<dyn ErasedExtensionInstance> = Arc::from(
                    <Node as ExtensionInstance<dyn EchoTasks>>::into_erased(node),
                );
                ((*id).to_owned(), erased)
            })
            .collect();
        Self { nodes }
    }
}

impl TaskDispatch for Registry {
    fn dispatch_task(
        &self,
        runtime: &TaskRuntime,
        task: TaskId,
        request: &RuntimeRequest,
    ) -> Option<Task<TaskReply>> {
        let node = self.nodes.get(&request.target.implementation_id)?;
        let context =
            ExtensionContext::with_transport(runtime.transport(), request.target.generation)
                .with_task_runtime(runtime.clone(), task);
        Some(node.process_task(&context, &request.method, &request.payload))
    }
}

fn runtime(ids: &[&str]) -> TaskRuntime {
    TaskRuntime::with_dispatch(Arc::new(Registry::new(ids)))
}

fn handle(runtime: &TaskRuntime, id: &str) -> EchoTasksHandle {
    EchoTasksHandle::new(runtime.transport(), RemoteTarget::new(id.to_owned(), 1))
}

#[test]
fn nested_async_calls_are_depth_first() {
    let runtime = runtime(&["a", "b", "c"]);
    let handle = handle(&runtime, "a");
    let root = runtime.start(
        async move {
            let value = handle.echo(vec!["b".into(), "c".into()], 0).await?;
            Ok(value.into_bytes())
        },
        None,
        false,
    );
    assert_eq!(runtime.run(usize::MAX), RunOutcome::Idle);
    let reply = runtime
        .take_reply(root)
        .expect("root task reply")
        .expect("root task succeeded");
    assert_eq!(String::from_utf8(reply).expect("utf8"), "c");
    assert_eq!(runtime.active_tasks(), 0);
}

#[test]
fn sync_method_works_next_to_async_methods() {
    let runtime = runtime(&["a"]);
    let handle = handle(&runtime, "a");
    assert_eq!(block_on(handle.name()).expect("name call"), "a");
    assert_eq!(runtime.active_tasks(), 0);
}

#[test]
fn async_method_suspends_across_budget() {
    let runtime = runtime(&["a"]);
    let handle = handle(&runtime, "a");
    let root = runtime.start(
        async move {
            let value = handle.echo(Vec::new(), 3).await?;
            Ok(value.into_bytes())
        },
        None,
        false,
    );
    assert_eq!(runtime.run(1), RunOutcome::BudgetExhausted);
    assert_eq!(runtime.run(usize::MAX), RunOutcome::Idle);
    let reply = runtime
        .take_reply(root)
        .expect("root task reply")
        .expect("root task succeeded");
    assert_eq!(String::from_utf8(reply).expect("utf8"), "a");
}

#[test]
fn cancelling_parent_cancels_children() {
    let runtime = runtime(&["a"]);
    let handle = handle(&runtime, "a");
    let root = runtime.start(
        async move {
            let value = handle.block().await?;
            Ok(value.into_bytes())
        },
        None,
        false,
    );
    assert_eq!(runtime.run(4), RunOutcome::BudgetExhausted);
    assert!(runtime.active_tasks() > 0);
    runtime.cancel(root);
    assert!(!runtime.contains(root));
    assert_eq!(runtime.run(usize::MAX), RunOutcome::Idle);
    assert_eq!(runtime.active_tasks(), 0);
}
