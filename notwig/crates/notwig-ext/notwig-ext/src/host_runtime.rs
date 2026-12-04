//! Host bridge from the scheduler to loaded extension instances.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use notwig_ext_api::{RemoteTarget, RuntimeRequest, TaskPoll};

use crate::call_state::HostCallState;
use crate::compiled::LoadedExtensions;
use crate::error::ExtensionError;
use crate::instance::ExtensionInstance;
use crate::scheduler::{
    CallId, CallSink, ExtensionRuntime, HostExtension, TaskId, TaskPoll as SchedulerTaskPoll,
};

/// Shared host scheduler.
pub(crate) type HostRuntime = Arc<Mutex<ExtensionRuntime<SchedulerHost>>>;

/// Creates the host-global scheduler for one loaded extension set.
pub(crate) fn new_host_runtime(
    loaded: Arc<LoadedExtensions>,
    calls: Arc<HostCallState>,
) -> HostRuntime {
    Arc::new(Mutex::new(ExtensionRuntime::new(SchedulerHost::new(
        loaded, calls,
    ))))
}

/// Bridge that owns stable extension instances for the scheduler.
pub(crate) struct SchedulerHost {
    loaded: Arc<LoadedExtensions>,
    calls: Arc<HostCallState>,
    instances: BTreeMap<String, ExtensionInstance>,
}

impl SchedulerHost {
    fn new(loaded: Arc<LoadedExtensions>, calls: Arc<HostCallState>) -> Self {
        Self {
            loaded,
            calls,
            instances: BTreeMap::new(),
        }
    }

    fn instance(&mut self, extension: &str) -> Result<&mut ExtensionInstance, ExtensionError> {
        if !self.instances.contains_key(extension) {
            let loaded =
                self.loaded.by_id.get(extension).ok_or_else(|| {
                    ExtensionError::Abi(format!("unknown extension `{extension}`"))
                })?;
            let runtime = loaded
                .runtime
                .as_ref()
                .ok_or_else(|| ExtensionError::Disabled(loaded.manifest.id.clone()))?;
            let instance = ExtensionInstance::instantiate_with_calls(
                runtime,
                &self.loaded.engines,
                &loaded.manifest.id,
                Arc::clone(&self.calls),
            )?;
            self.instances.insert(extension.to_owned(), instance);
        }
        self.instances
            .get_mut(extension)
            .ok_or_else(|| ExtensionError::Abi(format!("unknown extension `{extension}`")))
    }

    fn drain_calls(&mut self, calls: &mut dyn CallSink) {
        for queued in self.calls.take_requests() {
            let Some(extension) = self
                .loaded
                .by_implementation
                .get(&queued.request.target.implementation_id)
                .cloned()
            else {
                self.calls.complete(
                    queued.call,
                    TaskPoll::Error(notwig_ext_api::ExtensionError::new(format!(
                        "no extension owns implementation `{}`",
                        queued.request.target.implementation_id
                    ))),
                );
                continue;
            };
            let request = RuntimeRequest {
                target: queued.request.target,
                trait_hash: queued.request.trait_hash,
                abi_version: queued.request.abi_version,
                method: queued.request.method,
                payload: queued.request.payload,
            };
            calls.enqueue_at(
                CallId::from_raw(queued.call),
                TaskId::from_raw(queued.caller),
                &extension,
                request,
            );
        }
    }
}

impl HostExtension for SchedulerHost {
    fn start_task(
        &mut self,
        extension: &str,
        host_task: TaskId,
        request: &RuntimeRequest,
    ) -> Result<u64, notwig_ext_api::ExtensionError> {
        self.instance(extension)
            .map_err(|error| notwig_ext_api::ExtensionError::new(error.to_string()))?
            .start_task(host_task.get(), request)
            .map_err(|error| notwig_ext_api::ExtensionError::new(error.to_string()))
    }

    fn poll_task(
        &mut self,
        extension: &str,
        guest_task: u64,
        calls: &mut dyn CallSink,
    ) -> SchedulerTaskPoll {
        let poll = match self.instance(extension) {
            Ok(instance) => instance.poll_task(guest_task),
            Err(error) => Err(error),
        };
        self.drain_calls(calls);
        match poll {
            Ok(notwig_ext_api::TaskPoll::Pending) => SchedulerTaskPoll::Pending,
            Ok(notwig_ext_api::TaskPoll::Ready(bytes)) => SchedulerTaskPoll::Ready(bytes),
            Ok(notwig_ext_api::TaskPoll::Error(error)) => SchedulerTaskPoll::Error(error),
            Err(error) => {
                SchedulerTaskPoll::Error(notwig_ext_api::ExtensionError::new(error.to_string()))
            }
        }
    }

    fn release_task(&mut self, extension: &str, guest_task: u64) {
        if let Some(instance) = self.instances.get_mut(extension) {
            instance.release_task(guest_task);
        }
    }

    fn call_completed(
        &mut self,
        call: CallId,
        reply: &Result<Vec<u8>, notwig_ext_api::ExtensionError>,
    ) {
        self.calls
            .complete(call.get(), notwig_ext_api::TaskPoll::from(reply.clone()));
    }

    fn targets(&mut self, point_id: &str, trait_hash: u64, abi_version: u32) -> Vec<RemoteTarget> {
        self.calls.targets(point_id, trait_hash, abi_version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use notwig_ext_api::{
        ExtensionManifest, ExtensionStatus, HostCallRequest, RemoteTarget, RuntimeRequest, bitcode,
    };
    use wasmtime::Module;

    use crate::abi::ExtensionEngines;
    use crate::compiled::{ExtensionRuntime as LoadedRuntime, LoadedExtension, LoadedExtensions};

    const STUB_DEVICE: &str = r#"
  (func (export "notwig_device_describe") (param i32 i32) (result i64) i64.const 0)
  (func (export "notwig_device_create") (param i32 i32) (result i32) i32.const -1)
  (func (export "notwig_device_destroy") (param i32))
  (func (export "notwig_device_prepare") (param i32 i32 i32 i32) (result i32) i32.const 0)
  (func (export "notwig_device_set_param") (param i32 i32 i32 i32 f64) (result i32) i32.const 0)
  (func (export "notwig_device_process") (param i32 i32 i32 i32 i32 i64 i32) (result i32) i32.const 0)
  (func (export "notwig_device_latency") (param i32) (result i32) i32.const 0)
  (func (export "notwig_device_draw") (param i32 i32 i32) (result i64) i64.const 0)
"#;

    fn escape(bytes: &[u8]) -> String {
        use std::fmt::Write;
        let mut text = String::new();
        for byte in bytes {
            let _ = write!(text, "\\{byte:02x}");
        }
        text
    }

    fn packed(ptr: u32, len: u32) -> i64 {
        i64::try_from((u64::from(ptr) << 32) | u64::from(len)).unwrap_or(0)
    }

    fn module_a(request: &[u8], pending: &[u8], ready: &[u8]) -> String {
        format!(
            r#"(module
  (import "notwig.host" "call_start" (func $call_start (param i32 i32 i32) (result i32)))
  (import "notwig.host" "call_poll" (func $call_poll (param i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  (data (i32.const 1024) "{}")
  (data (i32.const 2048) "{}")
  (data (i32.const 3072) "{}")
  (global $caller (mut i32) (i32.const 0))
  (global $call (mut i32) (i32.const 0))
  (func (export "notwig_abi_version") (result i32) i32.const 10)
  (func (export "notwig_alloc") (param i32) (result i32) i32.const 4096)
  (func (export "notwig_free") (param i32 i32))
  {STUB_DEVICE}
  (func (export "notwig_task_start") (param i32 i32 i32) (result i32)
    (global.set $caller (local.get 0))
    i32.const 1)
  (func (export "notwig_task_poll") (param i32) (result i64)
    (if (result i64) (i32.eqz (global.get $call))
      (then
        (global.set $call
          (call $call_start
            (global.get $caller)
            (i32.const 1024)
            (i32.const {})))
        (i64.const {}))
      (else
        (drop (call $call_poll
          (global.get $call)
          (i32.const 8192)
          (i32.const 4096)))
        (i64.const {}))))
  (func (export "notwig_task_release") (param i32))
)"#,
            escape(request),
            escape(pending),
            escape(ready),
            request.len(),
            packed(2048, pending.len() as u32),
            packed(3072, ready.len() as u32),
        )
    }

    fn module_b(ready: &[u8]) -> String {
        format!(
            r#"(module
  (memory (export "memory") 1)
  (data (i32.const 1024) "{}")
  (func (export "notwig_abi_version") (result i32) i32.const 10)
  (func (export "notwig_alloc") (param i32) (result i32) i32.const 4096)
  (func (export "notwig_free") (param i32 i32))
  {STUB_DEVICE}
  (func (export "notwig_task_start") (param i32 i32 i32) (result i32) i32.const 1)
  (func (export "notwig_task_poll") (param i32) (result i64)
    i64.const {})
  (func (export "notwig_task_release") (param i32))
)"#,
            escape(ready),
            packed(1024, ready.len() as u32),
        )
    }

    fn manifest(id: &str) -> ExtensionManifest {
        ExtensionManifest {
            manifest_version: 2,
            id: id.to_owned(),
            name: id.to_owned(),
            vendor: String::new(),
            version: "0.1.0".to_owned(),
            api_version: notwig_ext_api::ABI_VERSION,
            entrypoints: Vec::new(),
            includes: Vec::new(),
            capabilities: Vec::new(),
            devices: Vec::new(),
            contributes: Vec::new(),
            description: None,
            image: None,
        }
    }

    fn loaded(
        engines: &ExtensionEngines,
        id: &str,
        implementation: &str,
        wasm: &str,
    ) -> Arc<LoadedExtension> {
        let bytes = wat::parse_str(wasm).expect("parse wat");
        let module = Module::from_binary(engines.engine(), &bytes).expect("compile wasm");
        Arc::new(LoadedExtension {
            dir: PathBuf::from("."),
            manifest: manifest(id),
            enabled: true,
            runtime: Some(LoadedRuntime::Wasm(module)),
            specs: Vec::new(),
            commands: Vec::new(),
            command_targets: std::collections::BTreeMap::new(),
            audio_sub_editors: Vec::new(),
            audio_sub_editor_targets: std::collections::BTreeMap::new(),
            bottom_panels: Vec::new(),
            bottom_panel_targets: std::collections::BTreeMap::new(),
            points: Vec::new(),
            typed_implementations: vec![implementation.to_owned()],
            typed_interfaces: Vec::new(),
            status: ExtensionStatus::Loaded,
            error: None,
        })
    }

    #[test]
    fn cross_package_task_call_round_trips_through_the_wasm_abi() {
        let engines = Arc::new(ExtensionEngines::new().expect("engine"));
        let call_request = HostCallRequest {
            target: RemoteTarget::new("b.impl", 1),
            trait_hash: 1,
            abi_version: notwig_ext_api::ABI_VERSION,
            method: "run".to_owned(),
            payload: Vec::new(),
        };
        let request_bytes = bitcode::serialize(&call_request).expect("encode call request");
        let pending = bitcode::serialize(&TaskPoll::Pending).expect("encode pending");
        let a_ready = bitcode::serialize(&TaskPoll::Ready(b"a".to_vec())).expect("encode a reply");
        let b_ready = bitcode::serialize(&TaskPoll::Ready(b"b".to_vec())).expect("encode b reply");

        let a = loaded(
            &engines,
            "a",
            "a.impl",
            &module_a(&request_bytes, &pending, &a_ready),
        );
        let b = loaded(&engines, "b", "b.impl", &module_b(&b_ready));
        let mut by_id = std::collections::BTreeMap::new();
        by_id.insert("a".to_owned(), Arc::clone(&a));
        by_id.insert("b".to_owned(), Arc::clone(&b));
        let mut by_implementation = std::collections::BTreeMap::new();
        by_implementation.insert("a.impl".to_owned(), "a".to_owned());
        by_implementation.insert("b.impl".to_owned(), "b".to_owned());
        let loaded = Arc::new(LoadedExtensions {
            engines: Arc::clone(&engines),
            by_id,
            by_implementation,
            by_type: std::collections::BTreeMap::new(),
            by_command: std::collections::BTreeMap::new(),
            by_command_target: std::collections::BTreeMap::new(),
            by_audio_sub_editor: std::collections::BTreeMap::new(),
            by_audio_sub_editor_target: std::collections::BTreeMap::new(),
            by_bottom_panel: std::collections::BTreeMap::new(),
            by_bottom_panel_target: std::collections::BTreeMap::new(),
            commands: std::collections::BTreeMap::new(),
            audio_sub_editors: std::collections::BTreeMap::new(),
            bottom_panels: std::collections::BTreeMap::new(),
            points: std::collections::BTreeMap::new(),
            infos: Vec::new(),
        });
        let calls = Arc::new(HostCallState::default());
        let mut runtime = ExtensionRuntime::new(SchedulerHost::new(loaded, calls));
        let root = RuntimeRequest {
            target: RemoteTarget::new("a.impl", 1),
            trait_hash: 1,
            abi_version: notwig_ext_api::ABI_VERSION,
            method: "run".to_owned(),
            payload: Vec::new(),
        };
        let reply = runtime.start_root("a", root).expect("root task");
        assert_eq!(reply, b"a");
    }
}
