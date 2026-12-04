#![allow(dead_code)]
//! A loaded extension instance behind either backend.

use std::sync::Arc;

use teilbar_ext::{ExtensionRegistrations, RuntimeRequest, RuntimeResponse, TaskPoll};

use crate::abi::{ExtensionEngines, ExtensionInstance as WasmInstance};
use crate::call_state::{HostCallState, QueuedCall};
use crate::compiled::ExtensionRuntime;
use crate::error::ExtensionError;

pub(crate) enum ExtensionInstance {
    Wasm(WasmInstance),
}

impl ExtensionInstance {
    pub(crate) fn instantiate_with_calls(
        runtime: &ExtensionRuntime,
        engines: &ExtensionEngines,
        extension_id: &str,
        calls: Arc<HostCallState>,
    ) -> Result<Self, ExtensionError> {
        match runtime {
            ExtensionRuntime::Wasm(module) => Ok(Self::Wasm(WasmInstance::instantiate(
                engines.engine(),
                module,
                extension_id,
                calls,
            )?)),
        }
    }

    pub(crate) fn start_task(
        &mut self,
        host_task: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.start_task(host_task, request),
        }
    }

    pub(crate) fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.poll_task(task),
        }
    }

    pub(crate) fn release_task(&mut self, task: u64) {
        match self {
            Self::Wasm(instance) => instance.release_task(task),
        }
    }

    pub(crate) fn host_calls(&self) -> Arc<HostCallState> {
        match self {
            Self::Wasm(instance) => instance.host_calls(),
        }
    }

    pub(crate) fn take_host_calls(&self) -> Vec<QueuedCall> {
        match self {
            Self::Wasm(instance) => instance.take_host_calls(),
        }
    }

    pub(crate) fn complete_host_call(&self, call: u64, reply: TaskPoll) {
        match self {
            Self::Wasm(instance) => instance.complete_host_call(call, reply),
        }
    }

    pub(crate) fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.update_assets(bytes),
        }
    }

    pub(crate) fn registrations(
        &mut self,
    ) -> Result<Option<ExtensionRegistrations>, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.registrations(),
        }
    }

    pub(crate) fn invoke(
        &mut self,
        request: &RuntimeRequest,
    ) -> Result<RuntimeResponse, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.invoke(request),
        }
    }
}
