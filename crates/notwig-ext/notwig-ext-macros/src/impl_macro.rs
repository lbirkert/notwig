use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, ImplItem, ItemImpl, Pat, PatType, parse_macro_input};

use crate::trait_macro::{is_extension_context, result_type};

pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let trait_path: syn::Path = match syn::parse(attr) {
        Ok(path) => path,
        Err(_) => {
            return syn::Error::new(
                proc_macro2::Span::call_site(),
                "expected #[notwig_ext_impl(Trait)]",
            )
            .to_compile_error()
            .into();
        }
    };
    let item_impl = parse_macro_input!(item as ItemImpl);
    if item_impl.trait_.is_some() {
        return syn::Error::new_spanned(
            &item_impl,
            "notwig_ext_impl must be applied to an inherent impl block",
        )
        .to_compile_error()
        .into();
    }
    if !item_impl.generics.params.is_empty() {
        return syn::Error::new_spanned(
            &item_impl.generics,
            "generic impl blocks are not supported",
        )
        .to_compile_error()
        .into();
    }
    let self_ty = &item_impl.self_ty;
    if let Some(kind) = ui_kind(&trait_path) {
        return expand_ui(&trait_path, self_ty, &item_impl, kind).into();
    }
    let request_ident = sibling_path(&trait_path, "Request");
    let response_ident = sibling_path(&trait_path, "Response");
    let dispatcher_ident = sibling_path(&trait_path, "Dispatcher");
    let context_ident = format_ident!("__notwig_context");
    let mut arms = Vec::new();
    for impl_item in &item_impl.items {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let sig = &method.sig;
        if sig.asyncness.is_some() {
            return syn::Error::new_spanned(sig.fn_token, "async methods are not supported")
                .to_compile_error()
                .into();
        }
        if sig.unsafety.is_some() || sig.abi.is_some() {
            return syn::Error::new_spanned(sig, "unsafe and extern methods are not supported")
                .to_compile_error()
                .into();
        }
        if !sig.generics.params.is_empty() {
            return syn::Error::new_spanned(&sig.generics, "generic methods are not supported")
                .to_compile_error()
                .into();
        }
        let inputs: Vec<&FnArg> = sig.inputs.iter().collect();
        let Some(FnArg::Receiver(receiver)) = inputs.first() else {
            return syn::Error::new_spanned(sig, "methods must take &self as the first argument")
                .to_compile_error()
                .into();
        };
        if receiver.reference.is_none() || receiver.mutability.is_some() {
            return syn::Error::new_spanned(receiver, "only &self receivers are supported")
                .to_compile_error()
                .into();
        }
        let rest = &inputs[1..];
        let (uses_context, wire_inputs) = match rest.split_first() {
            Some((FnArg::Typed(context), tail)) if is_extension_context(context.ty.as_ref()) => {
                (true, tail)
            }
            _ => (false, rest),
        };
        let mut wire = Vec::new();
        for input in wire_inputs {
            let FnArg::Typed(PatType { pat, ty, .. }) = input else {
                return syn::Error::new_spanned(input, "unsupported argument")
                    .to_compile_error()
                    .into();
            };
            let Pat::Ident(pat) = pat.as_ref() else {
                return syn::Error::new_spanned(pat, "arguments must be simple identifiers")
                    .to_compile_error()
                    .into();
            };
            wire.push((pat.ident.clone(), ty.as_ref().clone()));
        }
        if let Err(error) = result_type(&sig.output) {
            return error.to_compile_error().into();
        }
        let ident = &sig.ident;
        let method_name = ident.to_string();
        let names: Vec<_> = wire.iter().map(|(name, _)| name).collect();
        let pattern = if wire.is_empty() {
            quote!(#request_ident::#ident)
        } else {
            quote!(#request_ident::#ident { #(#names),* })
        };
        let call = if uses_context {
            quote!(Self::#ident(self, #context_ident #(, #names)*))
        } else {
            quote!(Self::#ident(self #(, #names)*))
        };
        arms.push(quote! {
            #method_name => {
                let request: #request_ident = ::notwig_ext_api::bitcode::deserialize::<#request_ident>(payload)
                    .map_err(|error| ::notwig_ext_api::ExtensionError::new(
                        format!("decode {} request: {error}", #method_name)
                    ))?;
                match request {
                    #pattern => {
                        let result = #call;
                        ::notwig_ext_api::bitcode::serialize(&#response_ident::#ident(result))
                            .map_err(|error| ::notwig_ext_api::ExtensionError::new(
                                format!("encode {} response: {error}", #method_name)
                            ))
                    }
                    _ => Err(::notwig_ext_api::ExtensionError::new("method payload mismatch")),
                }
            }
        });
    }

    let expanded = quote! {
        #item_impl

        impl #dispatcher_ident for #self_ty {
            fn dispatch_extension(
                &self,
                #context_ident: &::notwig_ext_api::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::core::result::Result<Vec<u8>, ::notwig_ext_api::ExtensionError> {
                match method {
                    #(#arms),*,
                    _ => Err(::notwig_ext_api::ExtensionError::new(format!(
                        "unknown {} method: {method}",
                        <dyn #trait_path as ::notwig_ext_api::ExtensionTrait>::TRAIT_ID
                    ))),
                }
            }
        }

        impl ::notwig_ext_api::ExtensionInstance<dyn #trait_path> for #self_ty {
            fn process(
                &self,
                context: &::notwig_ext_api::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::core::result::Result<Vec<u8>, ::notwig_ext_api::ExtensionError> {
                <Self as #dispatcher_ident>::dispatch_extension(self, context, method, payload)
            }
        }
    };
    expanded.into()
}

#[derive(Clone, Copy)]
enum UiKind {
    BottomPanel,
    AudioSubEditor,
}

fn ui_kind(trait_path: &syn::Path) -> Option<UiKind> {
    let ident = trait_path.segments.last()?.ident.to_string();
    match ident.as_str() {
        "BottomPanelExtension" => Some(UiKind::BottomPanel),
        "AudioSubEditorExtension" => Some(UiKind::AudioSubEditor),
        _ => None,
    }
}

fn expand_ui(
    trait_path: &syn::Path,
    self_ty: &syn::Type,
    item_impl: &syn::ItemImpl,
    kind: UiKind,
) -> proc_macro2::TokenStream {
    let self_ident = match self_ty {
        syn::Type::Path(path) => match path.path.segments.last() {
            Some(segment) => segment.ident.clone(),
            None => {
                return syn::Error::new_spanned(self_ty, "unsupported implementation type")
                    .to_compile_error();
            }
        },
        _ => {
            return syn::Error::new_spanned(self_ty, "unsupported implementation type")
                .to_compile_error();
        }
    };
    let mut descriptor = None;
    let mut draw = None;
    for impl_item in &item_impl.items {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let sig = &method.sig;
        if sig.asyncness.is_some() || sig.unsafety.is_some() || sig.abi.is_some() {
            return syn::Error::new_spanned(sig, "unsupported UI method signature")
                .to_compile_error();
        }
        if !sig.generics.params.is_empty() {
            return syn::Error::new_spanned(&sig.generics, "generic UI methods are not supported")
                .to_compile_error();
        }
        let inputs: Vec<&FnArg> = sig.inputs.iter().collect();
        let Some(FnArg::Receiver(receiver)) = inputs.first() else {
            return syn::Error::new_spanned(sig, "UI methods must take self").to_compile_error();
        };
        if receiver.reference.is_none() {
            return syn::Error::new_spanned(receiver, "UI methods must take &self or &mut self")
                .to_compile_error();
        }
        match sig.ident.to_string().as_str() {
            "descriptor" => {
                if inputs.len() != 1 {
                    return syn::Error::new_spanned(sig, "descriptor takes no arguments")
                        .to_compile_error();
                }
                descriptor = Some(sig.ident.clone());
            }
            "draw" => {
                if inputs.len() != 3 {
                    return syn::Error::new_spanned(
                        sig,
                        "UI draw must take &mut egui::Ui and the context",
                    )
                    .to_compile_error();
                }
                let FnArg::Typed(ui_arg) = inputs[1] else {
                    return syn::Error::new_spanned(inputs[1], "expected &mut egui::Ui")
                        .to_compile_error();
                };
                if !is_mut_ui(ui_arg.ty.as_ref()) {
                    return syn::Error::new_spanned(
                        ui_arg.ty.as_ref(),
                        "first draw argument must be &mut egui::Ui",
                    )
                    .to_compile_error();
                }
                let FnArg::Typed(_context_arg) = inputs[2] else {
                    return syn::Error::new_spanned(inputs[2], "expected the UI context")
                        .to_compile_error();
                };
                draw = Some(sig.ident.clone());
            }
            _ => {}
        }
    }
    let Some(descriptor) = descriptor else {
        return syn::Error::new_spanned(item_impl, "UI implementation needs a descriptor method")
            .to_compile_error();
    };
    let Some(draw) = draw else {
        return syn::Error::new_spanned(item_impl, "UI implementation needs a draw method")
            .to_compile_error();
    };
    let request_ident = sibling_path(trait_path, "Request");
    let response_ident = sibling_path(trait_path, "Response");
    let ui_object_ident = format_ident!("NotwigUi{}", self_ident);
    let (response_default, frame_init) = match kind {
        UiKind::BottomPanel => (
            quote!(::notwig_ext_api::BottomPanelResponse::none()),
            quote!(::notwig_ext_api::BottomPanelFrame {
                panel,
                effect: response.effect,
            }),
        ),
        UiKind::AudioSubEditor => (
            quote!(::notwig_ext_api::AudioSubEditorResponse::none()),
            quote!(::notwig_ext_api::AudioSubEditorFrame {
                panel,
                effect: response.effect,
                clipboard: response.clipboard,
            }),
        ),
    };
    quote! {
        #item_impl

        struct #ui_object_ident {
            inner: ::std::sync::Mutex<#self_ty>,
            context: ::std::sync::Mutex<::notwig_ext_api::egui::Context>,
        }

        impl ::notwig_ext_api::ErasedExtensionInstance for #ui_object_ident {
            fn trait_id(&self) -> &'static str {
                <dyn #trait_path as ::notwig_ext_api::ExtensionTrait>::TRAIT_ID
            }

            fn process(
                &self,
                _context: &::notwig_ext_api::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::core::result::Result<Vec<u8>, ::notwig_ext_api::ExtensionError> {
                match method {
                    "descriptor" => {
                        let request: #request_ident =
                            ::notwig_ext_api::bitcode::deserialize::<#request_ident>(payload)
                                .map_err(|error| ::notwig_ext_api::ExtensionError::new(
                                    format!("decode descriptor request: {error}")
                                ))?;
                        match request {
                            #request_ident::descriptor => {
                                let inner = self.inner.lock().map_err(|_| {
                                    ::notwig_ext_api::ExtensionError::new("UI state lock poisoned")
                                })?;
                                let descriptor = inner.#descriptor();
                                ::notwig_ext_api::bitcode::serialize(
                                    &#response_ident::descriptor(Ok(descriptor)),
                                )
                                .map_err(|error| ::notwig_ext_api::ExtensionError::new(
                                    format!("encode descriptor response: {error}")
                                ))
                            }
                            _ => Err(::notwig_ext_api::ExtensionError::new(
                                "descriptor payload mismatch",
                            )),
                        }
                    }
                    "draw" => {
                        let request: #request_ident =
                            ::notwig_ext_api::bitcode::deserialize::<#request_ident>(payload)
                                .map_err(|error| ::notwig_ext_api::ExtensionError::new(
                                    format!("decode draw request: {error}")
                                ))?;
                        match request {
                            #request_ident::draw { context } => {
                                let mut inner = self.inner.lock().map_err(|_| {
                                    ::notwig_ext_api::ExtensionError::new("UI state lock poisoned")
                                })?;
                                let egui = self.context.lock().map_err(|_| {
                                    ::notwig_ext_api::ExtensionError::new("UI egui lock poisoned")
                                })?;
                                let mut response = #response_default;
                                let panel = ::notwig_ext_api::panel_frame::run_frame(
                                    &egui,
                                    context.input.clone(),
                                    &context.theme,
                                    |ui| {
                                        response = inner.#draw(ui, &context);
                                    },
                                );
                                let frame = #frame_init;
                                frame.validate().map_err(::notwig_ext_api::ExtensionError::new)?;
                                ::notwig_ext_api::bitcode::serialize(
                                    &#response_ident::draw(Ok(frame)),
                                )
                                .map_err(|error| ::notwig_ext_api::ExtensionError::new(
                                    format!("encode draw response: {error}")
                                ))
                            }
                            _ => Err(::notwig_ext_api::ExtensionError::new(
                                "draw payload mismatch",
                            )),
                        }
                    }
                    _ => Err(::notwig_ext_api::ExtensionError::new(format!(
                        "unknown UI method: {method}"
                    ))),
                }
            }
        }

        impl ::notwig_ext_api::ExtensionInstance<dyn #trait_path> for #self_ty {
            fn into_erased(
                self,
            ) -> ::std::boxed::Box<dyn ::notwig_ext_api::ErasedExtensionInstance> {
                ::std::boxed::Box::new(#ui_object_ident {
                    inner: ::std::sync::Mutex::new(self),
                    context: ::std::sync::Mutex::new(
                        ::notwig_ext_api::egui::Context::default(),
                    ),
                })
            }
        }
    }
}

fn is_mut_ui(ty: &syn::Type) -> bool {
    let syn::Type::Reference(reference) = ty else {
        return false;
    };
    if reference.mutability.is_none() {
        return false;
    }
    let syn::Type::Path(path) = reference.elem.as_ref() else {
        return false;
    };
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Ui")
}

fn sibling_path(path: &syn::Path, suffix: &str) -> syn::Path {
    let mut path = path.clone();
    if let Some(segment) = path.segments.last_mut() {
        segment.ident = format_ident!("{}{}", segment.ident, suffix);
    }
    path
}
