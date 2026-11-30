//! Per-extension runtime threads and the routing transport.
//!
//! Each runtime owns its implementation objects on a dedicated thread. Callers
//! never touch those objects directly; they enqueue a request and wait for a
//! response. While a runtime waits for an outbound call it pumps its own queue,
//! so a call that re-enters the same extension resolves instead of deadlocking.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};

use notwig_ext_api::{
    ExtensionError, RemoteTarget, RpcTransport, RuntimeRequest, RuntimeResponse, SharedRpcTransport,
};

static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static CURRENT: RefCell<Option<Current>> = const { RefCell::new(None) };
}

struct Current {
    shared: Arc<RuntimeShared>,
    dispatcher: Rc<dyn RuntimeDispatch>,
}

/// Processes one request inside a runtime thread.
///
/// Implementations are owned by the runtime thread and must tolerate reentrant
/// calls while an outbound request is waiting.
pub trait RuntimeDispatch: 'static {
    /// Processes one request and returns its encoded response.
    fn invoke(&self, request: &RuntimeRequest) -> RuntimeResponse;
}

enum ReplyTarget {
    Runtime {
        caller: Arc<RuntimeShared>,
        request_id: u64,
    },
    Channel(Sender<RuntimeResponse>),
}

impl ReplyTarget {
    fn deliver(self, response: RuntimeResponse) {
        match self {
            Self::Runtime { caller, request_id } => {
                caller.deliver(request_id, response);
            }
            Self::Channel(sender) => {
                let _ = sender.send(response);
            }
        }
    }
}

struct Inbound {
    request: RuntimeRequest,
    reply: ReplyTarget,
}

struct RuntimeState {
    inbound: VecDeque<Inbound>,
    replies: BTreeMap<u64, RuntimeResponse>,
    shutdown: bool,
}

/// Shared handle used by the router to reach one runtime.
pub struct RuntimeShared {
    id: String,
    state: Mutex<RuntimeState>,
    wake: Condvar,
}

impl RuntimeShared {
    fn new(id: String) -> Self {
        Self {
            id,
            state: Mutex::new(RuntimeState {
                inbound: VecDeque::new(),
                replies: BTreeMap::new(),
                shutdown: false,
            }),
            wake: Condvar::new(),
        }
    }

    /// Stable runtime id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    fn enqueue(&self, item: Inbound) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.inbound.push_back(item);
        self.wake.notify_all();
    }

    fn deliver(&self, request_id: u64, response: RuntimeResponse) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.replies.insert(request_id, response);
        self.wake.notify_all();
    }
}

/// One running extension runtime thread.
pub struct ExtensionRuntime {
    shared: Arc<RuntimeShared>,
    join: Option<JoinHandle<()>>,
}

impl ExtensionRuntime {
    /// Spawns a runtime thread and constructs its dispatcher on that thread.
    pub fn spawn<D>(id: impl Into<String>, make: impl FnOnce() -> D + Send + 'static) -> Self
    where
        D: RuntimeDispatch + 'static,
    {
        let id = id.into();
        let shared = Arc::new(RuntimeShared::new(id.clone()));
        let thread_shared = Arc::clone(&shared);
        let join = thread::Builder::new()
            .name(format!("notwig-ext-{id}"))
            .spawn(move || {
                let dispatcher: Rc<dyn RuntimeDispatch> = Rc::new(make());
                run_loop(thread_shared, dispatcher);
            })
            .expect("spawn extension runtime thread");
        Self {
            shared,
            join: Some(join),
        }
    }

    /// Returns the shared runtime handle used by the router.
    #[must_use]
    pub fn shared(&self) -> Arc<RuntimeShared> {
        Arc::clone(&self.shared)
    }
}

impl Drop for ExtensionRuntime {
    fn drop(&mut self) {
        {
            let mut state = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.shutdown = true;
            self.shared.wake.notify_all();
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn run_loop(shared: Arc<RuntimeShared>, dispatcher: Rc<dyn RuntimeDispatch>) {
    loop {
        let inbound = {
            let mut state = shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            loop {
                if state.shutdown {
                    return;
                }
                if let Some(item) = state.inbound.pop_front() {
                    break item;
                }
                state = shared
                    .wake
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let current = Current {
            shared: Arc::clone(&shared),
            dispatcher: Rc::clone(&dispatcher),
        };
        let response = CURRENT.with(|slot| {
            *slot.borrow_mut() = Some(current);
            let response = dispatcher.invoke(&inbound.request);
            *slot.borrow_mut() = None;
            response
        });
        inbound.reply.deliver(response);
    }
}

fn invoke_pumped(
    target: Arc<RuntimeShared>,
    current: Current,
    request: RuntimeRequest,
) -> Result<Vec<u8>, ExtensionError> {
    let request_id = NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed);
    target.enqueue(Inbound {
        request,
        reply: ReplyTarget::Runtime {
            caller: Arc::clone(&current.shared),
            request_id,
        },
    });
    loop {
        let mut state = current
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(response) = state.replies.remove(&request_id) {
            return response.into_result();
        }
        if let Some(next) = state.inbound.pop_front() {
            drop(state);
            let response = current.dispatcher.invoke(&next.request);
            next.reply.deliver(response);
            continue;
        }
        let _guard = current
            .shared
            .wake
            .wait(state)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

/// Routes implementation ids to their owning runtime.
#[derive(Default)]
pub struct RuntimeRouter {
    routes: Mutex<BTreeMap<String, Arc<RuntimeShared>>>,
}

impl RuntimeRouter {
    /// Creates an empty router.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers one implementation route.
    pub fn register(&self, implementation_id: impl Into<String>, shared: Arc<RuntimeShared>) {
        self.routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(implementation_id.into(), shared);
    }

    /// Removes one implementation route.
    pub fn unregister(&self, implementation_id: &str) {
        self.routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(implementation_id);
    }

    fn route(&self, implementation_id: &str) -> Option<Arc<RuntimeShared>> {
        self.routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(implementation_id)
            .cloned()
    }

    /// Creates the transport used by generated handles.
    #[must_use]
    pub fn transport(self: &Arc<Self>) -> SharedRpcTransport {
        Arc::new(RouterTransport {
            router: Arc::clone(self),
        })
    }
}

struct RouterTransport {
    router: Arc<RuntimeRouter>,
}

impl RpcTransport for RouterTransport {
    fn invoke(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        let request = RuntimeRequest {
            target: target.clone(),
            trait_hash,
            abi_version,
            method: method.to_owned(),
            payload: payload.to_vec(),
        };
        let target_runtime = self
            .router
            .route(&target.implementation_id)
            .ok_or_else(|| {
                ExtensionError::new(format!(
                    "no runtime route for implementation `{}`",
                    target.implementation_id
                ))
            })?;
        let current = CURRENT.with(|slot| {
            slot.borrow().as_ref().map(|current| Current {
                shared: Arc::clone(&current.shared),
                dispatcher: Rc::clone(&current.dispatcher),
            })
        });
        if let Some(current) = current {
            invoke_pumped(target_runtime, current, request)
        } else {
            let (sender, receiver) = mpsc::channel();
            target_runtime.enqueue(Inbound {
                request,
                reply: ReplyTarget::Channel(sender),
            });
            receiver
                .recv()
                .map_err(|_| ExtensionError::new("extension runtime stopped"))?
                .into_result()
        }
    }
}
