#![allow(dead_code)]
//! WASM instance lifecycle: instantiation and per-export ABI calls.

use std::sync::Arc;

use teilbar_ext::{
    ABI_VERSION, MAX_OUTPUT_BYTES, PackRegistrations, RuntimeRequest, RuntimeResponse, TaskPoll,
};
use wasmtime::{Engine, Instance, Linker, Memory, Module, Store, StoreLimitsBuilder, TypedFunc};

use super::runtime::{self, RuntimeState};
use super::{ASSET_FUEL, FUEL_PER_CALL, WASM_MEMORY_LIMIT};
use crate::call_state::{QueuedCall, RuntimeCallState};
use crate::error::{ExtensionError, wasm_err};
use crate::wire::check_status;

type DeviceProcessFunc = TypedFunc<(u32, i32, u32, u32, i32, i32, u64), i32>;

pub(crate) struct ExtensionInstance {
    pub(super) store: Store<RuntimeState>,
    pub(super) memory: Memory,
    pub(super) alloc: TypedFunc<i32, i32>,
    pub(super) free: TypedFunc<(i32, i32), ()>,
    invoke: Option<TypedFunc<(i32, i32), i64>>,
    task_start: Option<TypedFunc<(i32, i32, i32), i32>>,
    task_poll: Option<TypedFunc<i32, i64>>,
    task_release: Option<TypedFunc<i32, ()>>,
    preload: Option<TypedFunc<(), i32>>,
    load: Option<TypedFunc<(), i32>>,
    unload: Option<TypedFunc<(), i32>>,
    registrations: Option<TypedFunc<(), i64>>,
    update_assets: Option<TypedFunc<(i32, i32), i32>>,
    pub(super) device_types: Option<TypedFunc<(i32, i32), i32>>,
    pub(super) device_descriptor: Option<TypedFunc<(i32, i32, i32, i32), i32>>,
    pub(super) device_create: Option<TypedFunc<(i32, i32), i32>>,
    pub(super) device_destroy: Option<TypedFunc<u32, ()>>,
    pub(super) device_prepare: Option<TypedFunc<(u32, u32, u32), i32>>,
    pub(super) device_set_param: Option<TypedFunc<(u32, u64, f32), i32>>,
    pub(super) device_process: Option<DeviceProcessFunc>,
    pub(super) device_latency: Option<TypedFunc<u32, u32>>,
}

impl ExtensionInstance {
    pub(crate) fn instantiate(
        engine: &Engine,
        module: &Module,
        extension_id: &str,
        calls: Arc<RuntimeCallState>,
    ) -> Result<Self, ExtensionError> {
        let mut instance = Self::create(engine, module, extension_id, calls)?;
        instance.preload_phase()?;
        instance.load_phase()?;
        Ok(instance)
    }

    pub(crate) fn instantiate_preload(
        engine: &Engine,
        module: &Module,
        extension_id: &str,
        calls: Arc<RuntimeCallState>,
    ) -> Result<Self, ExtensionError> {
        let mut instance = Self::create(engine, module, extension_id, calls)?;
        instance.preload_phase()?;
        Ok(instance)
    }

    fn create(
        engine: &Engine,
        module: &Module,
        extension_id: &str,
        calls: Arc<RuntimeCallState>,
    ) -> Result<Self, ExtensionError> {
        let limits = StoreLimitsBuilder::new()
            .memory_size(WASM_MEMORY_LIMIT)
            .build();
        let mut store = Store::new(
            engine,
            RuntimeState {
                extension_id: extension_id.to_owned(),
                limits,
                calls,
            },
        );
        store.limiter(|state| &mut state.limits);
        store.set_fuel(FUEL_PER_CALL).map_err(wasm_err)?;

        let mut linker = Linker::new(engine);
        runtime::install(&mut linker)?;
        let instance = linker.instantiate(&mut store, module).map_err(wasm_err)?;
        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| ExtensionError::MissingExport("memory".into()))?;

        let abi_version = instance
            .get_typed_func::<(), i32>(&mut store, "teilbar_abi_version")
            .map_err(|_| ExtensionError::MissingExport("teilbar_abi_version".into()))?;
        let version = abi_version.call(&mut store, ()).map_err(wasm_err)?;
        let expected = i32::try_from(ABI_VERSION)
            .map_err(|_| ExtensionError::Abi("ABI version does not fit in i32".into()))?;
        if version != expected {
            return Err(ExtensionError::Abi(format!(
                "extension ABI {version} does not match host {ABI_VERSION}"
            )));
        }

        let alloc = get_func(&instance, &mut store, "teilbar_alloc")?;
        let free = get_func(&instance, &mut store, "teilbar_free")?;
        let invoke = instance
            .get_typed_func::<(i32, i32), i64>(&mut store, "teilbar_ext_invoke")
            .ok();
        let task_start = instance
            .get_typed_func::<(i32, i32, i32), i32>(&mut store, "teilbar_task_start")
            .ok();
        let task_poll = instance
            .get_typed_func::<i32, i64>(&mut store, "teilbar_task_poll")
            .ok();
        let task_release = instance
            .get_typed_func::<i32, ()>(&mut store, "teilbar_task_release")
            .ok();
        let preload = instance
            .get_typed_func::<(), i32>(&mut store, "teilbar_ext_preload")
            .ok();
        let load = instance
            .get_typed_func::<(), i32>(&mut store, "teilbar_ext_load")
            .ok();
        let unload = instance
            .get_typed_func::<(), i32>(&mut store, "teilbar_ext_unload")
            .ok();
        let registrations = instance
            .get_typed_func::<(), i64>(&mut store, "teilbar_ext_registrations")
            .ok();
        let update_assets = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "teilbar_ext_update_assets")
            .ok();
        let device_types = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "teilbar_device_types")
            .ok();
        let device_descriptor = instance
            .get_typed_func::<(i32, i32, i32, i32), i32>(&mut store, "teilbar_device_descriptor")
            .ok();
        let device_create = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "teilbar_device_create")
            .ok();
        let device_destroy = instance
            .get_typed_func::<u32, ()>(&mut store, "teilbar_device_destroy")
            .ok();
        let device_prepare = instance
            .get_typed_func::<(u32, u32, u32), i32>(&mut store, "teilbar_device_prepare")
            .ok();
        let device_set_param = instance
            .get_typed_func::<(u32, u64, f32), i32>(&mut store, "teilbar_device_set_param")
            .ok();
        let device_process = instance
            .get_typed_func::<(u32, i32, u32, u32, i32, i32, u64), i32>(
                &mut store,
                "teilbar_device_process",
            )
            .ok();
        let device_latency = instance
            .get_typed_func::<u32, u32>(&mut store, "teilbar_device_latency")
            .ok();

        Ok(Self {
            store,
            memory,
            alloc,
            free,
            invoke,
            task_start,
            task_poll,
            task_release,
            preload,
            load,
            unload,
            registrations,
            update_assets,
            device_types,
            device_descriptor,
            device_create,
            device_destroy,
            device_prepare,
            device_set_param,
            device_process,
            device_latency,
        })
    }

    pub(crate) fn preload_phase(&mut self) -> Result<(), ExtensionError> {
        if let Some(preload) = self.preload.clone() {
            self.reset_fuel()?;
            let status = preload.call(&mut self.store, ()).map_err(wasm_err)?;
            check_status(status)?;
        }
        Ok(())
    }

    pub(crate) fn load_phase(&mut self) -> Result<(), ExtensionError> {
        if let Some(load) = self.load.clone() {
            self.reset_fuel()?;
            let status = load.call(&mut self.store, ()).map_err(wasm_err)?;
            check_status(status)?;
        }
        Ok(())
    }

    fn run_unload(&mut self) {
        if let Some(unload) = self.unload.clone() {
            let _ = self.reset_fuel();
            let _ = unload.call(&mut self.store, ());
        }
    }

    pub(crate) fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let Some(update_assets) = self.update_assets.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_ext_update_assets".into(),
            ));
        };
        let (ptr, len) = self.write_input(bytes)?;
        self.store.set_fuel(ASSET_FUEL).map_err(wasm_err)?;
        let status = update_assets
            .call(&mut self.store, (ptr, len))
            .map_err(wasm_err);
        self.free_input(ptr, len);
        check_status(status?)
    }

    pub(crate) fn registrations(&mut self) -> Result<Option<PackRegistrations>, ExtensionError> {
        let Some(registrations) = self.registrations.clone() else {
            return Ok(None);
        };
        self.reset_fuel()?;
        let packed = registrations.call(&mut self.store, ()).map_err(wasm_err)?;
        let bytes = self.read_packed_json(packed)?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| ExtensionError::Abi(format!("parse registrations: {error}")))
    }

    pub(crate) fn start_task(
        &mut self,
        task_id: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let Some(task_start) = self.task_start.clone() else {
            return Err(ExtensionError::MissingExport("teilbar_task_start".into()));
        };
        let task_id = i32::try_from(task_id)
            .map_err(|_| ExtensionError::Abi("host task id does not fit in i32".into()))?;
        let bytes = teilbar_ext::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode task request: {error}")))?;
        let (ptr, len) = self.write_input(&bytes)?;
        let task = task_start
            .call(&mut self.store, (task_id, ptr, len))
            .map_err(wasm_err);
        self.free_input(ptr, len);
        let task = task?;
        if task < 0 {
            return Err(ExtensionError::Abi("guest task start failed".into()));
        }
        Ok(u64::try_from(task).unwrap_or(0))
    }

    pub(crate) fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        let Some(task_poll) = self.task_poll.clone() else {
            return Err(ExtensionError::MissingExport("teilbar_task_poll".into()));
        };
        let task = i32::try_from(task)
            .map_err(|_| ExtensionError::Abi("task id does not fit in i32".into()))?;
        let packed = task_poll.call(&mut self.store, task).map_err(wasm_err)?;
        let bytes = self.read_packed_bytes(packed, MAX_OUTPUT_BYTES)?;
        teilbar_ext::bitcode::deserialize(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode task poll: {error}")))
    }

    pub(crate) fn release_task(&mut self, task: u64) {
        let Some(task_release) = self.task_release.clone() else {
            return;
        };
        if let Ok(task) = i32::try_from(task) {
            let _ = task_release.call(&mut self.store, task);
        }
    }

    pub(crate) fn host_calls(&self) -> Arc<RuntimeCallState> {
        Arc::clone(&self.store.data().calls)
    }

    pub(crate) fn take_host_calls(&self) -> Vec<QueuedCall> {
        self.store.data().calls.take_requests()
    }

    pub(crate) fn complete_host_call(&self, call: u64, reply: TaskPoll) {
        self.store.data().calls.complete(call, reply);
    }

    pub(crate) fn invoke(
        &mut self,
        request: &RuntimeRequest,
    ) -> Result<RuntimeResponse, ExtensionError> {
        let Some(invoke) = self.invoke.clone() else {
            return Err(ExtensionError::MissingExport("teilbar_ext_invoke".into()));
        };
        let payload = teilbar_ext::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode invoke request: {error}")))?;
        let (ptr, len) = self.write_input(&payload)?;
        self.reset_fuel()?;
        let packed = invoke.call(&mut self.store, (ptr, len)).map_err(wasm_err);
        self.free_input(ptr, len);
        let bytes = self.read_packed_bytes(packed?, MAX_OUTPUT_BYTES)?;
        teilbar_ext::bitcode::deserialize::<RuntimeResponse>(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode invoke response: {error}")))
    }

    pub(super) fn reset_fuel(&mut self) -> Result<(), ExtensionError> {
        self.store.set_fuel(FUEL_PER_CALL).map_err(wasm_err)
    }
}

impl Drop for ExtensionInstance {
    fn drop(&mut self) {
        self.run_unload();
    }
}

fn get_func<Params, Results>(
    instance: &Instance,
    store: &mut Store<RuntimeState>,
    name: &str,
) -> Result<TypedFunc<Params, Results>, ExtensionError>
where
    Params: wasmtime::WasmParams,
    Results: wasmtime::WasmResults,
{
    instance
        .get_typed_func::<Params, Results>(store, name)
        .map_err(|_| ExtensionError::MissingExport(name.to_owned()))
}
