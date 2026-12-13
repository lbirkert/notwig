use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemFn, parse_macro_input};

pub(crate) fn expand_load(item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_some() {
        return syn::Error::new_spanned(
            function.sig.fn_token,
            "teilbar_ext(load) entrypoint must not be async",
        )
        .to_compile_error()
        .into();
    }
    let entrypoint = &function.sig.ident;
    let wasm_module = format_ident!("__teilbar_ext_load_wasm_{}", entrypoint);
    let native_module = format_ident!("__teilbar_ext_load_native_{}", entrypoint);

    let wasm_host_calls = quote! {
        struct WasmRuntimeCalls;

        fn message_bus() -> ::std::sync::Arc<teilbar_ext::MessageBus> {
            static BUS: ::std::sync::OnceLock<::std::sync::Arc<teilbar_ext::MessageBus>> =
                ::std::sync::OnceLock::new();
            ::std::sync::Arc::clone(BUS.get_or_init(Default::default))
        }

        #[link(wasm_import_module = "teilbar.runtime")]
        unsafe extern "C" {
            #[link_name = "call_start"]
            fn host_call_start(caller: i32, ptr: i32, len: i32) -> i32;
            #[link_name = "call_poll"]
            fn host_call_poll(call: i32, out_ptr: i32, out_cap: i32) -> i32;
            #[link_name = "targets"]
            fn host_targets(
                point_ptr: i32,
                point_len: i32,
                trait_hash: i64,
                abi_version: i32,
                out_ptr: i32,
                out_cap: i32,
            ) -> i32;
        }

        impl teilbar_ext::RuntimeCalls for WasmRuntimeCalls {
            fn call_start(
                &self,
                caller: u64,
                target: &teilbar_ext::RemoteTarget,
                trait_hash: u64,
                abi_version: u32,
                method: &'static str,
                payload: &[u8],
            ) -> Result<u64, teilbar_ext::ExtensionError> {
                let request = teilbar_ext::RuntimeCallRequest {
                    target: target.clone(),
                    trait_hash,
                    abi_version,
                    method: method.to_owned(),
                    payload: payload.to_vec(),
                };
                let bytes = teilbar_ext::bitcode::serialize(&request).map_err(|error| {
                    teilbar_ext::ExtensionError::new(format!("encode host call: {error}"))
                })?;
                let caller = i32::try_from(caller).map_err(|_| {
                    teilbar_ext::ExtensionError::new("caller task id does not fit in i32")
                })?;
                let ptr = i32::try_from(bytes.as_ptr() as usize).map_err(|_| {
                    teilbar_ext::ExtensionError::new("host call request pointer does not fit")
                })?;
                let len = i32::try_from(bytes.len()).map_err(|_| {
                    teilbar_ext::ExtensionError::new("host call request is too large")
                })?;
                let call = unsafe { host_call_start(caller, ptr, len) };
                if call < 0 {
                    Err(teilbar_ext::ExtensionError::new(
                        "host rejected the extension call",
                    ))
                } else {
                    Ok(u64::try_from(call).unwrap_or(0))
                }
            }

            fn call_poll(&self, call: u64) -> teilbar_ext::TaskPoll {
                let Ok(call) = i32::try_from(call) else {
                    return teilbar_ext::TaskPoll::Error(
                        teilbar_ext::ExtensionError::new("call id does not fit in i32"),
                    );
                };
                let mut out = vec![0_u8; teilbar_ext::MAX_OUTPUT_BYTES];
                let len = unsafe { host_call_poll(call, out.as_mut_ptr() as i32, out.len() as i32) };
                if len < 0 {
                    return teilbar_ext::TaskPoll::Error(
                        teilbar_ext::ExtensionError::new("host call poll failed"),
                    );
                }
                let Ok(len) = usize::try_from(len) else {
                    return teilbar_ext::TaskPoll::Error(
                        teilbar_ext::ExtensionError::new("host call result is invalid"),
                    );
                };
                out.truncate(len);
                teilbar_ext::bitcode::deserialize(&out).unwrap_or_else(|error| {
                    teilbar_ext::TaskPoll::Error(teilbar_ext::ExtensionError::new(format!(
                        "decode host call result: {error}"
                    )))
                })
            }

            fn targets(
                &self,
                point_id: &str,
                trait_hash: u64,
                abi_version: u32,
            ) -> Result<Vec<teilbar_ext::RemoteTarget>, teilbar_ext::ExtensionError> {
                let point = point_id.as_bytes();
                let ptr = i32::try_from(point.as_ptr() as usize).map_err(|_| {
                    teilbar_ext::ExtensionError::new("point id pointer does not fit")
                })?;
                let len = i32::try_from(point.len()).map_err(|_| {
                    teilbar_ext::ExtensionError::new("point id is too large")
                })?;
                let hash = i64::try_from(trait_hash).unwrap_or(0);
                let abi = i32::try_from(abi_version).unwrap_or(-1);
                let mut out = vec![0_u8; teilbar_ext::MAX_OUTPUT_BYTES];
                let written = unsafe {
                    host_targets(
                        ptr,
                        len,
                        hash,
                        abi,
                        out.as_mut_ptr() as i32,
                        out.len() as i32,
                    )
                };
                if written < 0 {
                    return Err(teilbar_ext::ExtensionError::new(
                        "host target resolution failed",
                    ));
                }
                let Ok(written) = usize::try_from(written) else {
                    return Err(teilbar_ext::ExtensionError::new(
                        "host target result is invalid",
                    ));
                };
                out.truncate(written);
                teilbar_ext::bitcode::deserialize(&out).map_err(|error| {
                    teilbar_ext::ExtensionError::new(format!(
                        "decode host targets: {error}"
                    ))
                })
            }

            fn messages(&self) -> Option<::std::sync::Arc<teilbar_ext::MessageBus>> {
                Some(message_bus())
            }
        }
    };

    let native_host_calls = quote! {
        struct NativeRuntimeCalls {
            api: teilbar_ext::RuntimeApi,
        }

        fn message_bus() -> ::std::sync::Arc<teilbar_ext::MessageBus> {
            static BUS: ::std::sync::OnceLock<::std::sync::Arc<teilbar_ext::MessageBus>> =
                ::std::sync::OnceLock::new();
            ::std::sync::Arc::clone(BUS.get_or_init(Default::default))
        }

        unsafe impl Send for NativeRuntimeCalls {}
        unsafe impl Sync for NativeRuntimeCalls {}

        impl teilbar_ext::RuntimeCalls for NativeRuntimeCalls {
            fn call_start(
                &self,
                caller: u64,
                target: &teilbar_ext::RemoteTarget,
                trait_hash: u64,
                abi_version: u32,
                method: &'static str,
                payload: &[u8],
            ) -> Result<u64, teilbar_ext::ExtensionError> {
                let request = teilbar_ext::RuntimeCallRequest {
                    target: target.clone(),
                    trait_hash,
                    abi_version,
                    method: method.to_owned(),
                    payload: payload.to_vec(),
                };
                let bytes = teilbar_ext::bitcode::serialize(&request).map_err(|error| {
                    teilbar_ext::ExtensionError::new(format!("encode host call: {error}"))
                })?;
                let call = unsafe {
                    (self.api.call_start)(
                        self.api.context,
                        caller,
                        bytes.as_ptr(),
                        bytes.len(),
                    )
                };
                if call == 0 {
                    Err(teilbar_ext::ExtensionError::new(
                        "host rejected the extension call",
                    ))
                } else {
                    Ok(call)
                }
            }

            fn call_poll(&self, call: u64) -> teilbar_ext::TaskPoll {
                let mut out = vec![0_u8; teilbar_ext::MAX_OUTPUT_BYTES];
                let len = unsafe {
                    (self.api.call_poll)(
                        self.api.context,
                        call,
                        out.as_mut_ptr(),
                        out.len(),
                    )
                };
                if len < 0 {
                    return teilbar_ext::TaskPoll::Error(
                        teilbar_ext::ExtensionError::new("host call poll failed"),
                    );
                }
                let Ok(len) = usize::try_from(len) else {
                    return teilbar_ext::TaskPoll::Error(
                        teilbar_ext::ExtensionError::new("host call result is invalid"),
                    );
                };
                out.truncate(len);
                teilbar_ext::bitcode::deserialize(&out).unwrap_or_else(|error| {
                    teilbar_ext::TaskPoll::Error(teilbar_ext::ExtensionError::new(format!(
                        "decode host call result: {error}"
                    )))
                })
            }

            fn targets(
                &self,
                point_id: &str,
                trait_hash: u64,
                abi_version: u32,
            ) -> Result<Vec<teilbar_ext::RemoteTarget>, teilbar_ext::ExtensionError> {
                let point = point_id.as_bytes();
                let mut out = vec![0_u8; teilbar_ext::MAX_OUTPUT_BYTES];
                let written = unsafe {
                    (self.api.targets)(
                        self.api.context,
                        point.as_ptr(),
                        point.len(),
                        trait_hash,
                        abi_version,
                        out.as_mut_ptr(),
                        out.len(),
                    )
                };
                if written < 0 {
                    return Err(teilbar_ext::ExtensionError::new(
                        "host target resolution failed",
                    ));
                }
                let Ok(written) = usize::try_from(written) else {
                    return Err(teilbar_ext::ExtensionError::new(
                        "host target result is invalid",
                    ));
                };
                out.truncate(written);
                teilbar_ext::bitcode::deserialize(&out).map_err(|error| {
                    teilbar_ext::ExtensionError::new(format!(
                        "decode host targets: {error}"
                    ))
                })
            }

            fn messages(&self) -> Option<::std::sync::Arc<teilbar_ext::MessageBus>> {
                Some(message_bus())
            }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_runtime_install(api: *const teilbar_ext::RuntimeApi) -> i32 {
            catch_value(-1, || {
                if api.is_null() {
                    return -1;
                }
                let api = unsafe { *api };
                extension().set_runtime_calls(std::sync::Arc::new(NativeRuntimeCalls { api }));
                0
            })
        }
    };

    let wasm_task_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_task_start(
            task_id: i32,
            req_ptr: i32,
            req_len: i32,
        ) -> i32 {
            catch_value(-1, || {
                with_bytes(req_ptr, req_len, |bytes| {
                    let request = match teilbar_ext::bitcode::deserialize::<
                        teilbar_ext::RuntimeRequest,
                    >(bytes) {
                        Ok(request) => request,
                        Err(_) => return -1,
                    };
                    let Ok(task_id) = u64::try_from(task_id) else {
                        return -1;
                    };
                    extension()
                        .start_task(task_id, &request)
                        .map_or(-1, |task| i32::try_from(task).unwrap_or(-1))
                })
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_task_poll(task: i32) -> i64 {
            catch_value(0, || {
                let Ok(task) = u64::try_from(task) else {
                    return 0;
                };
                extension().poll_task_pointer(task)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_task_release(task: u64) {
            catch_unit(|| extension().release_task(task));
        }
    };

    let native_task_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_task_start(
            task_id: u64,
            req_ptr: *const u8,
            req_len: usize,
        ) -> i32 {
            catch_value(-1, || {
                unsafe {
                    with_bytes_ptr(req_ptr, req_len, |bytes| {
                        let request = match teilbar_ext::bitcode::deserialize::<
                            teilbar_ext::RuntimeRequest,
                        >(bytes) {
                            Ok(request) => request,
                            Err(_) => return -1,
                        };
                        extension()
                            .start_task(task_id, &request)
                            .map_or(-1, |task| i32::try_from(task).unwrap_or(-1))
                    })
                }
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_task_poll(task: u64) -> TeilbarNativeBytes {
            catch_value(TeilbarNativeBytes::empty(), || {
                extension()
                    .poll_task_result(task)
                    .map_or_else(TeilbarNativeBytes::empty, |(ptr, len)| {
                        TeilbarNativeBytes { ptr, len }
                    })
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_task_release(task: u64) {
            catch_unit(|| extension().release_task(task));
        }
    };

    let wasm_device_exports = quote! {
        fn write_device_bytes(bytes: &[u8], out_ptr: i32, out_cap: i32) -> i32 {
            unsafe {
                with_bytes_mut(out_ptr, out_cap, |out| {
                    let Ok(len) = i32::try_from(bytes.len()) else {
                        return -1;
                    };
                    if bytes.len() > out.len() {
                        return -1;
                    }
                    out[..bytes.len()].copy_from_slice(bytes);
                    len
                })
            }
            .unwrap_or(-1)
        }

        fn device_status(result: Result<(), teilbar_ext::ExtensionError>) -> i32 {
            match result {
                Ok(()) => AbiStatus::Ok.as_i32(),
                Err(_) => AbiStatus::Error.as_i32(),
            }
        }

        fn unknown_device() -> Result<(), teilbar_ext::ExtensionError> {
            Err(teilbar_ext::ExtensionError::new("unknown device handle"))
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_types(out_ptr: i32, out_cap: i32) -> i32 {
            catch_value(-1, || {
                let Ok(bytes) = serde_json::to_vec(&teilbar_ext::device_types()) else {
                    return -1;
                };
                write_device_bytes(&bytes, out_ptr, out_cap)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_descriptor(
            type_ptr: i32,
            type_len: i32,
            out_ptr: i32,
            out_cap: i32,
        ) -> i32 {
            catch_value(-1, || {
                with_bytes(type_ptr, type_len, |bytes| {
                    let Ok(type_id) = std::str::from_utf8(bytes) else {
                        return -1;
                    };
                    let Some(descriptor) = teilbar_ext::device_descriptor(type_id) else {
                        return -1;
                    };
                    write_device_bytes(&descriptor, out_ptr, out_cap)
                })
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_create(type_ptr: i32, type_len: i32) -> i32 {
            catch_value(-1, || {
                with_bytes(type_ptr, type_len, |bytes| {
                    let Ok(type_id) = std::str::from_utf8(bytes) else {
                        return -1;
                    };
                    match teilbar_ext::create_device(type_id) {
                        Some(handle) => i32::try_from(handle.get()).unwrap_or(-1),
                        None => -1,
                    }
                })
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_destroy(handle: u32) {
            catch_unit(|| {
                if let Some(handle) = DeviceHandle::from_raw(handle) {
                    teilbar_ext::destroy_device(handle);
                }
            });
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_prepare(
            handle: u32,
            sample_rate: u32,
            block_size: u32,
        ) -> i32 {
            catch_value(AbiStatus::Error.as_i32(), || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return AbiStatus::InvalidArgument.as_i32();
                };
                device_status(
                    teilbar_ext::with_device(handle, |device| {
                        device.prepare(sample_rate, block_size)
                    })
                    .unwrap_or_else(unknown_device),
                )
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_set_param(handle: u32, id: u64, value: f32) -> i32 {
            catch_value(AbiStatus::Error.as_i32(), || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return AbiStatus::InvalidArgument.as_i32();
                };
                device_status(
                    teilbar_ext::with_device(handle, |device| device.set_param(id, value))
                        .unwrap_or_else(unknown_device),
                )
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_process(
            handle: u32,
            samples_ptr: i32,
            frames: u32,
            channels: u32,
            events_ptr: i32,
            events_len: i32,
            sample_position: u64,
        ) -> i32 {
            catch_value(AbiStatus::Error.as_i32(), || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return AbiStatus::InvalidArgument.as_i32();
                };
                unsafe {
                    with_samples_mut(samples_ptr, frames, channels, |samples| {
                        let process = |events: &[u8]| {
                            device_status(
                                teilbar_ext::with_device(handle, |device| {
                                    device.process(
                                        frames,
                                        channels,
                                        samples,
                                        events,
                                        sample_position,
                                    )
                                })
                                .unwrap_or_else(unknown_device),
                            )
                        };
                        if events_len == 0 {
                            process(&[])
                        } else {
                            with_bytes(events_ptr, events_len, process)
                                .unwrap_or(AbiStatus::InvalidArgument.as_i32())
                        }
                    })
                }
                .unwrap_or(AbiStatus::InvalidArgument.as_i32())
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_latency(handle: u32) -> u32 {
            catch_value(0, || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return 0;
                };
                teilbar_ext::with_device(handle, |device| device.latency()).unwrap_or(0)
            })
        }
    };

    let native_device_exports = quote! {
        fn write_device_bytes(bytes: &[u8], out_ptr: *mut u8, out_cap: usize) -> isize {
            unsafe {
                with_bytes_mut_ptr(out_ptr, out_cap, |out| {
                    let Ok(len) = isize::try_from(bytes.len()) else {
                        return -1;
                    };
                    if bytes.len() > out.len() {
                        return -1;
                    }
                    out[..bytes.len()].copy_from_slice(bytes);
                    len
                })
            }
            .unwrap_or(-1)
        }

        fn device_status(result: Result<(), teilbar_ext::ExtensionError>) -> i32 {
            match result {
                Ok(()) => AbiStatus::Ok.as_i32(),
                Err(_) => AbiStatus::Error.as_i32(),
            }
        }

        fn unknown_device() -> Result<(), teilbar_ext::ExtensionError> {
            Err(teilbar_ext::ExtensionError::new("unknown device handle"))
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_types(out_ptr: *mut u8, out_cap: usize) -> isize {
            catch_value(-1, || {
                let Ok(bytes) = serde_json::to_vec(&teilbar_ext::device_types()) else {
                    return -1;
                };
                write_device_bytes(&bytes, out_ptr, out_cap)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_descriptor(
            type_ptr: *const u8,
            type_len: usize,
            out_ptr: *mut u8,
            out_cap: usize,
        ) -> isize {
            catch_value(-1, || {
                unsafe {
                    with_str_ptr(type_ptr, type_len, |type_id| {
                        let Some(descriptor) = teilbar_ext::device_descriptor(type_id) else {
                            return -1;
                        };
                        write_device_bytes(&descriptor, out_ptr, out_cap)
                    })
                }
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_create(type_ptr: *const u8, type_len: usize) -> u32 {
            catch_value(0, || {
                unsafe {
                    with_str_ptr(type_ptr, type_len, |type_id| {
                        teilbar_ext::create_device(type_id)
                            .map_or(0, |handle| handle.get())
                    })
                }
                .unwrap_or(0)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_destroy(handle: u32) {
            catch_unit(|| {
                if let Some(handle) = DeviceHandle::from_raw(handle) {
                    teilbar_ext::destroy_device(handle);
                }
            });
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_prepare(
            handle: u32,
            sample_rate: u32,
            block_size: u32,
        ) -> i32 {
            catch_value(AbiStatus::Error.as_i32(), || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return AbiStatus::InvalidArgument.as_i32();
                };
                device_status(
                    teilbar_ext::with_device(handle, |device| {
                        device.prepare(sample_rate, block_size)
                    })
                    .unwrap_or_else(unknown_device),
                )
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_set_param(handle: u32, id: u64, value: f32) -> i32 {
            catch_value(AbiStatus::Error.as_i32(), || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return AbiStatus::InvalidArgument.as_i32();
                };
                device_status(
                    teilbar_ext::with_device(handle, |device| device.set_param(id, value))
                        .unwrap_or_else(unknown_device),
                )
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_process(
            handle: u32,
            samples_ptr: *mut f32,
            frames: u32,
            channels: u32,
            events_ptr: *const u8,
            events_len: usize,
            sample_position: u64,
        ) -> i32 {
            catch_value(AbiStatus::Error.as_i32(), || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return AbiStatus::InvalidArgument.as_i32();
                };
                let frames = usize::try_from(frames).unwrap_or(0);
                let channels = usize::try_from(channels).unwrap_or(0);
                let total = frames.checked_mul(channels).unwrap_or(0);
                if samples_ptr.is_null() || total > teilbar_ext::MAX_SAMPLES {
                    return AbiStatus::InvalidArgument.as_i32();
                }
                let samples = unsafe { std::slice::from_raw_parts_mut(samples_ptr, total) };
                let events = if events_len == 0 {
                    Vec::new()
                } else {
                    let Some(bytes) =
                        (unsafe { with_bytes_ptr(events_ptr, events_len, |bytes| bytes.to_vec()) })
                    else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    bytes
                };
                device_status(
                    teilbar_ext::with_device(handle, |device| {
                        device.process(
                            frames as u32,
                            channels as u32,
                            samples,
                            &events,
                            sample_position,
                        )
                    })
                    .unwrap_or_else(unknown_device),
                )
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn teilbar_device_latency(handle: u32) -> u32 {
            catch_value(0, || {
                let Some(handle) = DeviceHandle::from_raw(handle) else {
                    return 0;
                };
                teilbar_ext::with_device(handle, |device| device.latency()).unwrap_or(0)
            })
        }
    };

    let panic_guards = quote! {
        fn catch_status(f: impl FnOnce() -> i32) -> i32 {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                Ok(status) => status,
                Err(_) => AbiStatus::Error.as_i32(),
            }
        }

        fn catch_value<T>(fallback: T, f: impl FnOnce() -> T) -> T {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                Ok(value) => value,
                Err(_) => fallback,
            }
        }

        fn catch_unit(f: impl FnOnce()) {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        }
    };

    let expanded = quote! {
        #function

        #[cfg(target_arch = "wasm32")]
        #[doc(hidden)]
        #[allow(non_snake_case)]
        mod #wasm_module {
            #![allow(unsafe_code)]

            use teilbar_ext::abi::{alloc, free, with_bytes, with_bytes_mut, with_samples_mut};
            use teilbar_ext::{ABI_VERSION, AbiStatus, DeviceHandle, Extension, ExtensionPack};

            fn load_extension(extension: &mut ExtensionPack) {
                extension.set_runtime_calls(std::sync::Arc::new(WasmRuntimeCalls));
                super::#entrypoint(extension);
            }

            fn extension() -> &'static Extension {
                teilbar_ext::lifecycle::ensure_loaded(load_extension)
            }

            #wasm_host_calls

            #panic_guards

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_ext_load() -> i32 {
                catch_status(|| match teilbar_ext::lifecycle::run_load(load_extension) {
                    Ok(()) => AbiStatus::Ok.as_i32(),
                    Err(status) => status.as_i32(),
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_ext_update_assets(ptr: i32, len: i32) -> i32 {
                catch_status(|| {
                    with_bytes(ptr, len, |bytes| {
                        match teilbar_ext::update_assets_bytes(bytes) {
                            Ok(()) => AbiStatus::Ok.as_i32(),
                            Err(_) => AbiStatus::Error.as_i32(),
                        }
                    })
                    .unwrap_or_else(|| AbiStatus::Error.as_i32())
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_ext_registrations() -> i64 {
                catch_value(0, || extension().registrations_pointer())
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_abi_version() -> i32 {
                i32::try_from(ABI_VERSION).unwrap_or(0)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_alloc(len: i32) -> i32 {
                catch_value(-1, || alloc(len))
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_free(ptr: i32, len: i32) {
                catch_unit(|| free(ptr, len));
            }

            #wasm_task_exports
            #wasm_device_exports
        }

        #[cfg(not(target_arch = "wasm32"))]
        #[doc(hidden)]
        #[allow(non_snake_case)]
        mod #native_module {
            #![allow(unsafe_code)]

            use teilbar_ext::abi::{with_bytes_mut_ptr, with_bytes_ptr, with_str_ptr};
            use teilbar_ext::{ABI_VERSION, AbiStatus, DeviceHandle, Extension, ExtensionPack};

            fn load_extension(extension: &mut ExtensionPack) {
                super::#entrypoint(extension);
            }

            fn extension() -> &'static Extension {
                teilbar_ext::lifecycle::ensure_loaded(load_extension)
            }

            #native_host_calls

            #panic_guards

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_ext_load() -> i32 {
                catch_status(|| match teilbar_ext::lifecycle::run_load(load_extension) {
                    Ok(()) => AbiStatus::Ok.as_i32(),
                    Err(status) => status.as_i32(),
                })
            }

            /// Two-word pointer/length result shared with the native host.
            #[repr(C)]
            pub struct TeilbarNativeBytes {
                pub ptr: *const u8,
                pub len: usize,
            }

            impl TeilbarNativeBytes {
                fn empty() -> Self {
                    Self {
                        ptr: std::ptr::null(),
                        len: 0,
                    }
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_ext_update_assets(ptr: *const u8, len: usize) -> i32 {
                catch_status(|| {
                    unsafe {
                        with_bytes_ptr(ptr, len, |bytes| {
                            match teilbar_ext::update_assets_bytes(bytes) {
                                Ok(()) => AbiStatus::Ok.as_i32(),
                                Err(_) => AbiStatus::Error.as_i32(),
                            }
                        })
                    }
                    .unwrap_or_else(|| AbiStatus::Error.as_i32())
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_ext_registrations() -> TeilbarNativeBytes {
                catch_value(TeilbarNativeBytes::empty(), || {
                    extension()
                        .registrations_result()
                        .map_or_else(TeilbarNativeBytes::empty, |(ptr, len)| {
                            TeilbarNativeBytes { ptr: ptr as *const u8, len }
                        })
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn teilbar_abi_version() -> i32 {
                i32::try_from(ABI_VERSION).unwrap_or(0)
            }

            #native_task_exports
            #native_device_exports
        }
    };
    expanded.into()
}
