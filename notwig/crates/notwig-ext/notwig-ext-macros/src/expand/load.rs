use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemFn, parse_macro_input};

pub(crate) fn expand_load(item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_some() {
        return syn::Error::new_spanned(
            function.sig.fn_token,
            "notwig_ext(load) entrypoint must not be async",
        )
        .to_compile_error()
        .into();
    }
    let entrypoint = &function.sig.ident;
    let wasm_module = format_ident!("__notwig_ext_load_wasm_{}", entrypoint);
    let native_module = format_ident!("__notwig_ext_load_native_{}", entrypoint);
    let wasm_draw_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_device_draw(
            handle: i32,
            ctx_ptr: i32,
            ctx_len: i32,
        ) -> i64 {
            catch_value(0, || {
                with_bytes(ctx_ptr, ctx_len, |bytes| {
                    extension().draw_pointer(handle, bytes)
                })
                .unwrap_or(0)
            })
        }
    };
    let native_draw_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_device_draw(
            handle: i32,
            ctx_ptr: *const u8,
            ctx_len: usize,
        ) -> NotwigNativeBytes {
            catch_value(NotwigNativeBytes::empty(), || {
                unsafe {
                    with_bytes_ptr(ctx_ptr, ctx_len, |bytes| {
                        extension()
                            .draw_bytes(handle, bytes)
                            .map_or_else(NotwigNativeBytes::empty, |(ptr, len)| {
                                NotwigNativeBytes { ptr, len }
                            })
                    })
                }
                .unwrap_or_else(NotwigNativeBytes::empty)
            })
        }
    };
    let wasm_invoke_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_ext_invoke(req_ptr: i32, req_len: i32) -> i64 {
            catch_value(0, || {
                with_bytes(req_ptr, req_len, |bytes| {
                    extension().invoke_pointer(bytes)
                })
                .unwrap_or(0)
            })
        }
    };
    let native_invoke_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_ext_invoke(
            req_ptr: *const u8,
            req_len: usize,
        ) -> NotwigNativeBytes {
            catch_value(NotwigNativeBytes::empty(), || {
                unsafe {
                    with_bytes_ptr(req_ptr, req_len, |bytes| {
                        extension().invoke_result(bytes).map_or_else(
                            NotwigNativeBytes::empty,
                            |(ptr, len)| NotwigNativeBytes { ptr, len },
                        )
                    })
                }
                .unwrap_or_else(NotwigNativeBytes::empty)
            })
        }
    };
    let wasm_host_calls = quote! {
        struct WasmHostCalls;

        #[link(wasm_import_module = "notwig.host")]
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

        impl notwig_contracts::HostCalls for WasmHostCalls {
            fn call_start(
                &self,
                caller: u64,
                target: &notwig_contracts::RemoteTarget,
                trait_hash: u64,
                abi_version: u32,
                method: &'static str,
                payload: &[u8],
            ) -> Result<u64, notwig_contracts::ExtensionError> {
                let request = notwig_contracts::HostCallRequest {
                    target: target.clone(),
                    trait_hash,
                    abi_version,
                    method: method.to_owned(),
                    payload: payload.to_vec(),
                };
                let bytes = notwig_contracts::bitcode::serialize(&request).map_err(|error| {
                    notwig_contracts::ExtensionError::new(format!("encode host call: {error}"))
                })?;
                let caller = i32::try_from(caller).map_err(|_| {
                    notwig_contracts::ExtensionError::new("caller task id does not fit in i32")
                })?;
                let ptr = i32::try_from(bytes.as_ptr() as usize).map_err(|_| {
                    notwig_contracts::ExtensionError::new("host call request pointer does not fit")
                })?;
                let len = i32::try_from(bytes.len()).map_err(|_| {
                    notwig_contracts::ExtensionError::new("host call request is too large")
                })?;
                let call = unsafe { host_call_start(caller, ptr, len) };
                if call < 0 {
                    Err(notwig_contracts::ExtensionError::new(
                        "host rejected the extension call",
                    ))
                } else {
                    Ok(u64::try_from(call).unwrap_or(0))
                }
            }

            fn call_poll(&self, call: u64) -> notwig_contracts::TaskPoll {
                let Ok(call) = i32::try_from(call) else {
                    return notwig_contracts::TaskPoll::Error(
                        notwig_contracts::ExtensionError::new("call id does not fit in i32"),
                    );
                };
                let mut out = vec![0_u8; notwig_contracts::MAX_OUTPUT_BYTES];
                let len = unsafe { host_call_poll(call, out.as_mut_ptr() as i32, out.len() as i32) };
                if len < 0 {
                    return notwig_contracts::TaskPoll::Error(
                        notwig_contracts::ExtensionError::new("host call poll failed"),
                    );
                }
                let Ok(len) = usize::try_from(len) else {
                    return notwig_contracts::TaskPoll::Error(
                        notwig_contracts::ExtensionError::new("host call result is invalid"),
                    );
                };
                out.truncate(len);
                notwig_contracts::bitcode::deserialize(&out).unwrap_or_else(|error| {
                    notwig_contracts::TaskPoll::Error(notwig_contracts::ExtensionError::new(format!(
                        "decode host call result: {error}"
                    )))
                })
            }

            fn targets(
                &self,
                point_id: &str,
                trait_hash: u64,
                abi_version: u32,
            ) -> Result<Vec<notwig_contracts::RemoteTarget>, notwig_contracts::ExtensionError> {
                let point = point_id.as_bytes();
                let ptr = i32::try_from(point.as_ptr() as usize).map_err(|_| {
                    notwig_contracts::ExtensionError::new("point id pointer does not fit")
                })?;
                let len = i32::try_from(point.len()).map_err(|_| {
                    notwig_contracts::ExtensionError::new("point id is too large")
                })?;
                let hash = i64::try_from(trait_hash).unwrap_or(0);
                let abi = i32::try_from(abi_version).unwrap_or(-1);
                let mut out = vec![0_u8; notwig_contracts::MAX_OUTPUT_BYTES];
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
                    return Err(notwig_contracts::ExtensionError::new(
                        "host target resolution failed",
                    ));
                }
                let Ok(written) = usize::try_from(written) else {
                    return Err(notwig_contracts::ExtensionError::new(
                        "host target result is invalid",
                    ));
                };
                out.truncate(written);
                notwig_contracts::bitcode::deserialize(&out).map_err(|error| {
                    notwig_contracts::ExtensionError::new(format!(
                        "decode host targets: {error}"
                    ))
                })
            }
        }
    };

    let native_host_calls = quote! {
        struct NativeHostCalls {
            api: notwig_contracts::HostApi,
        }

        unsafe impl Send for NativeHostCalls {}
        unsafe impl Sync for NativeHostCalls {}

        impl notwig_contracts::HostCalls for NativeHostCalls {
            fn call_start(
                &self,
                caller: u64,
                target: &notwig_contracts::RemoteTarget,
                trait_hash: u64,
                abi_version: u32,
                method: &'static str,
                payload: &[u8],
            ) -> Result<u64, notwig_contracts::ExtensionError> {
                let request = notwig_contracts::HostCallRequest {
                    target: target.clone(),
                    trait_hash,
                    abi_version,
                    method: method.to_owned(),
                    payload: payload.to_vec(),
                };
                let bytes = notwig_contracts::bitcode::serialize(&request).map_err(|error| {
                    notwig_contracts::ExtensionError::new(format!("encode host call: {error}"))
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
                    Err(notwig_contracts::ExtensionError::new(
                        "host rejected the extension call",
                    ))
                } else {
                    Ok(call)
                }
            }

            fn call_poll(&self, call: u64) -> notwig_contracts::TaskPoll {
                let mut out = vec![0_u8; notwig_contracts::MAX_OUTPUT_BYTES];
                let len = unsafe {
                    (self.api.call_poll)(
                        self.api.context,
                        call,
                        out.as_mut_ptr(),
                        out.len(),
                    )
                };
                if len < 0 {
                    return notwig_contracts::TaskPoll::Error(
                        notwig_contracts::ExtensionError::new("host call poll failed"),
                    );
                }
                let Ok(len) = usize::try_from(len) else {
                    return notwig_contracts::TaskPoll::Error(
                        notwig_contracts::ExtensionError::new("host call result is invalid"),
                    );
                };
                out.truncate(len);
                notwig_contracts::bitcode::deserialize(&out).unwrap_or_else(|error| {
                    notwig_contracts::TaskPoll::Error(notwig_contracts::ExtensionError::new(format!(
                        "decode host call result: {error}"
                    )))
                })
            }

            fn targets(
                &self,
                point_id: &str,
                trait_hash: u64,
                abi_version: u32,
            ) -> Result<Vec<notwig_contracts::RemoteTarget>, notwig_contracts::ExtensionError> {
                let point = point_id.as_bytes();
                let mut out = vec![0_u8; notwig_contracts::MAX_OUTPUT_BYTES];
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
                    return Err(notwig_contracts::ExtensionError::new(
                        "host target resolution failed",
                    ));
                }
                let Ok(written) = usize::try_from(written) else {
                    return Err(notwig_contracts::ExtensionError::new(
                        "host target result is invalid",
                    ));
                };
                out.truncate(written);
                notwig_contracts::bitcode::deserialize(&out).map_err(|error| {
                    notwig_contracts::ExtensionError::new(format!(
                        "decode host targets: {error}"
                    ))
                })
            }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_host_install(
            api: *const notwig_contracts::HostApi,
        ) -> i32 {
            catch_value(-1, || {
                if api.is_null() {
                    return -1;
                }
                let api = unsafe { *api };
                extension().set_host_calls(std::sync::Arc::new(NativeHostCalls { api }));
                0
            })
        }
    };

    let wasm_task_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_task_start(
            host_task: i32,
            req_ptr: i32,
            req_len: i32,
        ) -> i32 {
            catch_value(-1, || {
                with_bytes(req_ptr, req_len, |bytes| {
                    let request = match notwig_contracts::bitcode::deserialize::<
                        notwig_contracts::RuntimeRequest,
                    >(bytes) {
                        Ok(request) => request,
                        Err(_) => return -1,
                    };
                    let Ok(host_task) = u64::try_from(host_task) else {
                        return -1;
                    };
                    extension()
                        .start_task(host_task, &request)
                        .map_or(-1, |task| i32::try_from(task).unwrap_or(-1))
                })
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_task_poll(task: i32) -> i64 {
            catch_value(0, || {
                let Ok(task) = u64::try_from(task) else {
                    return 0;
                };
                extension().poll_task_pointer(task)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_task_release(task: u64) {
            catch_unit(|| extension().release_task(task));
        }
    };

    let native_task_exports = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_task_start(
            host_task: u64,
            req_ptr: *const u8,
            req_len: usize,
        ) -> i32 {
            catch_value(-1, || {
                unsafe {
                    with_bytes_ptr(req_ptr, req_len, |bytes| {
                        let request = match notwig_contracts::bitcode::deserialize::<
                            notwig_contracts::RuntimeRequest,
                        >(bytes) {
                            Ok(request) => request,
                            Err(_) => return -1,
                        };
                        extension()
                            .start_task(host_task, &request)
                            .map_or(-1, |task| i32::try_from(task).unwrap_or(-1))
                    })
                }
                .unwrap_or(-1)
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_task_poll(task: u64) -> NotwigNativeBytes {
            catch_value(NotwigNativeBytes::empty(), || {
                extension()
                    .poll_task_result(task)
                    .map_or_else(NotwigNativeBytes::empty, |(ptr, len)| {
                        NotwigNativeBytes { ptr, len }
                    })
            })
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn notwig_task_release(task: u64) {
            catch_unit(|| extension().release_task(task));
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

            use notwig_contracts::abi::{alloc, free, read_param_id, with_bytes, with_str};
            use notwig_contracts::{ABI_VERSION, AbiStatus, Extension, ExtensionBuilder, NOTE_EVENT_BYTES};

            fn load_extension(extension: &mut ExtensionBuilder) {
                extension.set_host_calls(std::sync::Arc::new(WasmHostCalls));
                super::#entrypoint(extension);
            }

            fn extension() -> &'static Extension {
                notwig_contracts::lifecycle::ensure_loaded(load_extension)
            }

            #wasm_host_calls

            #panic_guards

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_ext_load() -> i32 {
                catch_status(|| match notwig_contracts::lifecycle::run_load(load_extension) {
                    Ok(()) => AbiStatus::Ok.as_i32(),
                    Err(status) => status.as_i32(),
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_ext_update_assets(ptr: i32, len: i32) -> i32 {
                catch_status(|| {
                    with_bytes(ptr, len, |bytes| {
                        match notwig_contracts::update_assets_bytes(bytes) {
                            Ok(()) => AbiStatus::Ok.as_i32(),
                            Err(_) => AbiStatus::Error.as_i32(),
                        }
                    })
                    .unwrap_or_else(|| AbiStatus::Error.as_i32())
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_ext_registrations() -> i64 {
                catch_value(0, || extension().registrations_pointer())
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_abi_version() -> i32 {
                i32::try_from(ABI_VERSION).unwrap_or(1)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_alloc(len: i32) -> i32 {
                catch_value(-1, || alloc(len))
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_free(ptr: i32, len: i32) {
                catch_unit(|| free(ptr, len));
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_describe(type_ptr: i32, type_len: i32) -> i64 {
                catch_value(0, || {
                    with_str(type_ptr, type_len, |type_id| {
                        extension().describe_pointer(type_id)
                    })
                    .unwrap_or(0)
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_create(type_ptr: i32, type_len: i32) -> i32 {
                catch_value(-1, || {
                    with_str(type_ptr, type_len, |type_id| {
                        extension().create_device(type_id)
                    })
                    .unwrap_or(-1)
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_destroy(handle: i32) {
                catch_unit(|| extension().destroy_device(handle));
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_prepare(
                handle: i32,
                sample_rate: i32,
                _max_block: i32,
                channels: i32,
            ) -> i32 {
                catch_status(|| {
                    let Ok(sample_rate) = u32::try_from(sample_rate) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    let Ok(channels) = u16::try_from(channels) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    match extension().prepare(handle, sample_rate, channels) {
                        Ok(()) => AbiStatus::Ok.as_i32(),
                        Err(status) => status.as_i32(),
                    }
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_set_param(
                handle: i32,
                param_ptr: i32,
                param_len: i32,
                _tag: i32,
                value: f64,
            ) -> i32 {
                catch_status(|| {
                    let Some(param_id) = read_param_id(param_ptr, param_len) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    match extension().set_param(handle, param_id, value) {
                        Ok(true) => AbiStatus::Ok.as_i32(),
                        Ok(false) => AbiStatus::InvalidArgument.as_i32(),
                        Err(status) => status.as_i32(),
                    }
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_process(
                handle: i32,
                audio_ptr: i32,
                frames: i32,
                events_ptr: i32,
                event_count: i32,
                _sample_position: i64,
                _playing: i32,
            ) -> i32 {
                catch_status(|| {
                    let Ok(frames) = usize::try_from(frames) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    if frames == 0 {
                        return AbiStatus::Ok.as_i32();
                    }
                    if event_count == 0 {
                        return match extension().process(handle, audio_ptr, frames, &[]) {
                            Ok(()) => AbiStatus::Ok.as_i32(),
                            Err(status) => status.as_i32(),
                        };
                    }
                    let events_len = match event_count.checked_mul(NOTE_EVENT_BYTES as i32) {
                        Some(len) => len,
                        None => return AbiStatus::InvalidArgument.as_i32(),
                    };
                    with_bytes(events_ptr, events_len, |events| {
                        match extension().process(handle, audio_ptr, frames, events) {
                            Ok(()) => AbiStatus::Ok.as_i32(),
                            Err(status) => status.as_i32(),
                        }
                    })
                    .unwrap_or(AbiStatus::InvalidArgument.as_i32())
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_latency(handle: i32) -> i32 {
                catch_value(0, || {
                    i32::try_from(extension().latency(handle)).unwrap_or(0)
                })
            }
           #wasm_draw_exports
           #wasm_invoke_exports
           #wasm_task_exports
        }

        #[cfg(not(target_arch = "wasm32"))]
        #[doc(hidden)]
        #[allow(non_snake_case)]
        mod #native_module {
            #![allow(unsafe_code)]

            use notwig_contracts::abi::{
                read_param_id_ptr, with_bytes_ptr, with_str_ptr,
            };
            use notwig_contracts::{ABI_VERSION, AbiStatus, Extension, ExtensionBuilder, NOTE_EVENT_BYTES};

            fn load_extension(extension: &mut ExtensionBuilder) {
                super::#entrypoint(extension);
            }

            fn extension() -> &'static Extension {
                notwig_contracts::lifecycle::ensure_loaded(load_extension)
            }

            #native_host_calls

            #panic_guards

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_ext_load() -> i32 {
                catch_status(|| match notwig_contracts::lifecycle::run_load(load_extension) {
                    Ok(()) => AbiStatus::Ok.as_i32(),
                    Err(status) => status.as_i32(),
                })
            }

            /// Two-word pointer/length result shared with the native host.
            #[repr(C)]
            pub struct NotwigNativeBytes {
                pub ptr: *const u8,
                pub len: usize,
            }

            impl NotwigNativeBytes {
                fn empty() -> Self {
                    Self {
                        ptr: std::ptr::null(),
                        len: 0,
                    }
                }

                fn from_bytes(bytes: &[u8]) -> Self {
                    Self {
                        ptr: bytes.as_ptr(),
                        len: bytes.len(),
                    }
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_ext_update_assets(ptr: *const u8, len: usize) -> i32 {
                catch_status(|| {
                    unsafe {
                        with_bytes_ptr(ptr, len, |bytes| {
                            match notwig_contracts::update_assets_bytes(bytes) {
                                Ok(()) => AbiStatus::Ok.as_i32(),
                                Err(_) => AbiStatus::Error.as_i32(),
                            }
                        })
                    }
                    .unwrap_or_else(|| AbiStatus::Error.as_i32())
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_ext_registrations() -> NotwigNativeBytes {
                catch_value(NotwigNativeBytes::empty(), || {
                    extension()
                        .registrations_result()
                        .map_or_else(NotwigNativeBytes::empty, |(ptr, len)| {
                            NotwigNativeBytes { ptr: ptr as *const u8, len }
                        })
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_abi_version() -> i32 {
                i32::try_from(ABI_VERSION).unwrap_or(1)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_describe(
                type_ptr: *const u8,
                type_len: usize,
            ) -> NotwigNativeBytes {
                catch_value(NotwigNativeBytes::empty(), || {
                    unsafe {
                        with_str_ptr(type_ptr, type_len, |type_id| {
                            extension().describe_bytes(type_id).map_or_else(
                                NotwigNativeBytes::empty,
                                NotwigNativeBytes::from_bytes,
                            )
                        })
                    }
                    .unwrap_or_else(NotwigNativeBytes::empty)
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_create(
                type_ptr: *const u8,
                type_len: usize,
            ) -> i32 {
                catch_value(-1, || {
                    unsafe {
                        with_str_ptr(type_ptr, type_len, |type_id| {
                            extension().create_device(type_id)
                        })
                    }
                    .unwrap_or(-1)
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_destroy(handle: i32) {
                catch_unit(|| extension().destroy_device(handle));
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_prepare(
                handle: i32,
                sample_rate: i32,
                _max_block: i32,
                channels: i32,
            ) -> i32 {
                catch_status(|| {
                    let Ok(sample_rate) = u32::try_from(sample_rate) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    let Ok(channels) = u16::try_from(channels) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    match extension().prepare(handle, sample_rate, channels) {
                        Ok(()) => AbiStatus::Ok.as_i32(),
                        Err(status) => status.as_i32(),
                    }
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_set_param(
                handle: i32,
                param_ptr: *const u8,
                param_len: usize,
                _tag: i32,
                value: f64,
            ) -> i32 {
                catch_status(|| {
                    let Some(param_id) = (unsafe { read_param_id_ptr(param_ptr, param_len) }) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    match extension().set_param(handle, param_id, value) {
                        Ok(true) => AbiStatus::Ok.as_i32(),
                        Ok(false) => AbiStatus::InvalidArgument.as_i32(),
                        Err(status) => status.as_i32(),
                    }
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_process(
                handle: i32,
                audio_ptr: *mut f32,
                frames: i32,
                events_ptr: *const u8,
                event_count: i32,
                _sample_position: i64,
                _playing: i32,
            ) -> i32 {
                catch_status(|| {
                    let Ok(frames) = usize::try_from(frames) else {
                        return AbiStatus::InvalidArgument.as_i32();
                    };
                    if frames == 0 {
                        return AbiStatus::Ok.as_i32();
                    }
                    if event_count == 0 {
                        return match unsafe {
                            extension().process_ptr(handle, audio_ptr, frames, &[])
                        } {
                            Ok(()) => AbiStatus::Ok.as_i32(),
                            Err(status) => status.as_i32(),
                        };
                    }
                    let event_count = match usize::try_from(event_count) {
                        Ok(count) => count,
                        Err(_) => return AbiStatus::InvalidArgument.as_i32(),
                    };
                    let events_len = match event_count.checked_mul(NOTE_EVENT_BYTES) {
                        Some(len) => len,
                        None => return AbiStatus::InvalidArgument.as_i32(),
                    };
                    unsafe {
                        with_bytes_ptr(events_ptr, events_len, |events| {
                            match extension().process_ptr(handle, audio_ptr, frames, events) {
                                Ok(()) => AbiStatus::Ok.as_i32(),
                                Err(status) => status.as_i32(),
                            }
                        })
                    }
                    .unwrap_or(AbiStatus::InvalidArgument.as_i32())
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn notwig_device_latency(handle: i32) -> i32 {
                catch_value(0, || {
                    i32::try_from(extension().latency(handle)).unwrap_or(0)
                })
            }
           #native_draw_exports
           #native_invoke_exports
           #native_task_exports
        }
    };
    expanded.into()
}
