#![allow(dead_code)]
//! Host-side calls to the real-time device exports of a WASM extension.

use super::instance::ExtensionInstance;
use crate::error::{ExtensionError, wasm_err};
use crate::wire::check_status;

const DEVICE_OUTPUT_BYTES: i32 = 64 * 1024;

impl ExtensionInstance {
    pub(crate) fn device_types(&mut self) -> Result<Vec<String>, ExtensionError> {
        let Some(function) = self.device_types.clone() else {
            return Ok(Vec::new());
        };
        self.reset_fuel()?;
        let ptr = self.alloc_audio(usize::try_from(DEVICE_OUTPUT_BYTES).unwrap_or(0))?;
        let len = function
            .call(&mut self.store, (ptr, DEVICE_OUTPUT_BYTES))
            .map_err(wasm_err)?;
        if len < 0 {
            self.free_input(ptr, DEVICE_OUTPUT_BYTES);
            return Err(ExtensionError::Abi("device type query failed".into()));
        }
        let bytes = self.read_bytes(ptr, len)?;
        self.free_input(ptr, DEVICE_OUTPUT_BYTES);
        serde_json::from_slice(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("parse device types: {error}")))
    }

    pub(crate) fn device_descriptor(&mut self, type_id: &str) -> Result<Vec<u8>, ExtensionError> {
        let Some(function) = self.device_descriptor.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_device_descriptor".into(),
            ));
        };
        self.reset_fuel()?;
        let (type_ptr, type_len) = self.write_input(type_id.as_bytes())?;
        let out_ptr = self.alloc_audio(usize::try_from(DEVICE_OUTPUT_BYTES).unwrap_or(0))?;
        let len = function
            .call(
                &mut self.store,
                (type_ptr, type_len, out_ptr, DEVICE_OUTPUT_BYTES),
            )
            .map_err(wasm_err)?;
        self.free_input(type_ptr, type_len);
        if len < 0 {
            self.free_input(out_ptr, DEVICE_OUTPUT_BYTES);
            return Err(ExtensionError::Abi("device descriptor query failed".into()));
        }
        let bytes = self.read_bytes(out_ptr, len)?;
        self.free_input(out_ptr, DEVICE_OUTPUT_BYTES);
        Ok(bytes)
    }

    pub(crate) fn device_create(&mut self, type_id: &str) -> Result<u32, ExtensionError> {
        let Some(function) = self.device_create.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_device_create".into(),
            ));
        };
        self.reset_fuel()?;
        let (ptr, len) = self.write_input(type_id.as_bytes())?;
        let handle = function
            .call(&mut self.store, (ptr, len))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        if handle <= 0 {
            return Err(ExtensionError::Abi(format!(
                "extension could not create device {type_id}"
            )));
        }
        u32::try_from(handle).map_err(|_| ExtensionError::Abi("device handle is too large".into()))
    }

    pub(crate) fn device_destroy(&mut self, handle: u32) {
        let Some(function) = self.device_destroy.clone() else {
            return;
        };
        let _ = self.reset_fuel();
        let _ = function.call(&mut self.store, handle);
    }

    pub(crate) fn device_prepare(
        &mut self,
        handle: u32,
        sample_rate: u32,
        block_size: u32,
    ) -> Result<(), ExtensionError> {
        let Some(function) = self.device_prepare.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_device_prepare".into(),
            ));
        };
        self.reset_fuel()?;
        check_status(
            function
                .call(&mut self.store, (handle, sample_rate, block_size))
                .map_err(wasm_err)?,
        )
    }

    pub(crate) fn device_set_param(
        &mut self,
        handle: u32,
        id: u64,
        value: f32,
    ) -> Result<(), ExtensionError> {
        let Some(function) = self.device_set_param.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_device_set_param".into(),
            ));
        };
        self.reset_fuel()?;
        check_status(
            function
                .call(&mut self.store, (handle, id, value))
                .map_err(wasm_err)?,
        )
    }

    pub(crate) fn device_process(
        &mut self,
        handle: u32,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        sample_position: u64,
    ) -> Result<(), ExtensionError> {
        let Some(function) = self.device_process.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_device_process".into(),
            ));
        };
        let expected = usize::try_from(frames)
            .ok()
            .and_then(|frames| frames.checked_mul(usize::try_from(channels).ok()?))
            .ok_or_else(|| ExtensionError::Abi("device buffer size overflow".into()))?;
        if samples.len() != expected {
            return Err(ExtensionError::Abi("device buffer size mismatch".into()));
        }
        let bytes = usize::try_from(frames)
            .ok()
            .and_then(|frames| frames.checked_mul(4))
            .and_then(|bytes| bytes.checked_mul(usize::try_from(channels).ok()?))
            .ok_or_else(|| ExtensionError::Abi("device buffer is too large".into()))?;
        let ptr = self.alloc_audio(bytes)?;
        let (events_ptr, events_len) = if events.is_empty() {
            (0, 0)
        } else {
            self.write_input(events)?
        };
        for (index, sample) in samples.iter().enumerate() {
            let offset = i32::try_from(index * 4)
                .map_err(|_| ExtensionError::Abi("device buffer is too large".into()))?;
            self.write_bytes(ptr + offset, &sample.to_le_bytes())?;
        }
        self.reset_fuel()?;
        let status = function
            .call(
                &mut self.store,
                (
                    handle,
                    ptr,
                    frames,
                    channels,
                    events_ptr,
                    events_len,
                    sample_position,
                ),
            )
            .map_err(wasm_err)?;
        if events_len > 0 {
            self.free_input(events_ptr, events_len);
        }
        if let Err(error) = check_status(status) {
            self.free_input(ptr, i32::try_from(bytes).unwrap_or(i32::MAX));
            return Err(error);
        }
        for (index, sample) in samples.iter_mut().enumerate() {
            let offset = i32::try_from(index * 4)
                .map_err(|_| ExtensionError::Abi("device buffer is too large".into()))?;
            let mut encoded = [0_u8; 4];
            self.read_into(ptr + offset, &mut encoded)?;
            *sample = f32::from_le_bytes(encoded);
        }
        self.free_input(ptr, i32::try_from(bytes).unwrap_or(i32::MAX));
        Ok(())
    }

    pub(crate) fn device_latency(&mut self, handle: u32) -> Result<u32, ExtensionError> {
        let Some(function) = self.device_latency.clone() else {
            return Err(ExtensionError::MissingExport(
                "teilbar_device_latency".into(),
            ));
        };
        self.reset_fuel()?;
        function.call(&mut self.store, handle).map_err(wasm_err)
    }
}
