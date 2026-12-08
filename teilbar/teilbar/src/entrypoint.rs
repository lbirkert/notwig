//! One abstraction over WASM, native, and in-process extension entrypoints.

use std::path::Path;
use std::sync::Arc;

use teilbar_ext::{Extension, PackRegistrations, RuntimeRequest, TaskPoll};
use wasmtime::Module;

use crate::abi::ExtensionEngines;
use crate::abi::ExtensionInstance as WasmInstance;
use crate::abi::NativeInstance;
use crate::call_state::RuntimeCallState;
use crate::device::{DeviceBinding, DeviceSet, collect_devices};
use crate::error::ExtensionError;

pub(crate) trait Entrypoint: Send + Sync {
    fn registrations(&mut self) -> Result<Option<PackRegistrations>, ExtensionError>;
    fn start_task(&mut self, task_id: u64, request: &RuntimeRequest)
    -> Result<u64, ExtensionError>;
    fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError>;
    fn release_task(&mut self, task: u64);
    fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError>;
    fn devices(&mut self) -> Result<DeviceSet, ExtensionError>;
}

pub(crate) struct WasmEntrypoint {
    engines: Arc<ExtensionEngines>,
    module: Module,
    calls: Arc<RuntimeCallState>,
    id: String,
    phase: u8,
    instance: Option<WasmInstance>,
}

impl WasmEntrypoint {
    pub(crate) fn new(
        engines: Arc<ExtensionEngines>,
        module: Module,
        calls: Arc<RuntimeCallState>,
        id: String,
    ) -> Self {
        Self {
            engines,
            module,
            calls,
            id,
            phase: 0,
            instance: None,
        }
    }
}

impl Entrypoint for WasmEntrypoint {
    fn registrations(&mut self) -> Result<Option<PackRegistrations>, ExtensionError> {
        if self.phase == 0 {
            let mut instance = WasmInstance::instantiate_preload(
                self.engines.engine(),
                &self.module,
                &self.id,
                Arc::clone(&self.calls),
            )?;
            let registrations = instance.registrations()?;
            self.phase = 1;
            return Ok(registrations);
        }
        if self.instance.is_none() {
            self.instance = Some(WasmInstance::instantiate(
                self.engines.engine(),
                &self.module,
                &self.id,
                Arc::clone(&self.calls),
            )?);
        }
        self.instance.as_mut().expect("instance").registrations()
    }

    fn start_task(
        &mut self,
        task_id: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let instance = self.instance.get_or_insert_with(|| {
            WasmInstance::instantiate(
                self.engines.engine(),
                &self.module,
                &self.id,
                Arc::clone(&self.calls),
            )
            .expect("instantiate")
        });
        instance.start_task(task_id, request)
    }

    fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        let Some(instance) = &mut self.instance else {
            return Err(ExtensionError::Abi("no WASM instance is running".into()));
        };
        instance.poll_task(task)
    }

    fn release_task(&mut self, task: u64) {
        if let Some(instance) = &mut self.instance {
            instance.release_task(task);
        }
    }

    fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let instance = self.instance.get_or_insert_with(|| {
            WasmInstance::instantiate(
                self.engines.engine(),
                &self.module,
                &self.id,
                Arc::clone(&self.calls),
            )
            .expect("instantiate")
        });
        instance.update_assets(bytes)
    }

    fn devices(&mut self) -> Result<DeviceSet, ExtensionError> {
        let instance = WasmInstance::instantiate(
            self.engines.engine(),
            &self.module,
            &self.id,
            Arc::clone(&self.calls),
        )?;
        collect_devices(DeviceBinding::Wasm(instance))
            .map_err(|error| ExtensionError::Abi(error.to_string()))
    }
}

pub(crate) struct NativeEntrypoint {
    instance: NativeInstance,
    path: std::path::PathBuf,
    calls: Arc<RuntimeCallState>,
}

impl NativeEntrypoint {
    pub(crate) fn new(path: &Path, calls: Arc<RuntimeCallState>) -> Result<Self, ExtensionError> {
        Ok(Self {
            instance: NativeInstance::load(path, Arc::clone(&calls))?,
            path: path.to_owned(),
            calls,
        })
    }
}

impl Entrypoint for NativeEntrypoint {
    fn registrations(&mut self) -> Result<Option<PackRegistrations>, ExtensionError> {
        self.instance.registrations()
    }
    fn start_task(
        &mut self,
        task_id: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        self.instance.start_task(task_id, request)
    }
    fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        self.instance.poll_task(task)
    }
    fn release_task(&mut self, task: u64) {
        self.instance.release_task(task);
    }
    fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError> {
        self.instance.update_assets(bytes)
    }

    fn devices(&mut self) -> Result<DeviceSet, ExtensionError> {
        let instance = NativeInstance::load(&self.path, Arc::clone(&self.calls))?;
        collect_devices(DeviceBinding::Native(instance))
            .map_err(|error| ExtensionError::Abi(error.to_string()))
    }
}

pub(crate) struct InternalEntrypoint {
    extension: Arc<Extension>,
}

impl InternalEntrypoint {
    pub(crate) fn new(extension: Arc<Extension>) -> Self {
        Self { extension }
    }
}

impl Entrypoint for InternalEntrypoint {
    fn registrations(&mut self) -> Result<Option<PackRegistrations>, ExtensionError> {
        Ok(Some(self.extension.registrations()))
    }
    fn start_task(
        &mut self,
        task_id: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        self.extension
            .start_task(task_id, request)
            .map_err(|error| ExtensionError::Abi(error.to_string()))
    }
    fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        Ok(self.extension.poll_task(task))
    }
    fn release_task(&mut self, task: u64) {
        self.extension.release_task(task);
    }
    fn update_assets(&mut self, _bytes: &[u8]) -> Result<(), ExtensionError> {
        Ok(())
    }

    fn devices(&mut self) -> Result<DeviceSet, ExtensionError> {
        Ok(DeviceSet::empty())
    }
}
