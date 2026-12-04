use proc_macro::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::{
    FnArg, GenericArgument, ItemTrait, Pat, PatType, PathArguments, ReturnType, TraitItem,
    TraitItemFn, Type,
};

pub(crate) fn expand(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item: ItemTrait = syn::parse_macro_input!(item as ItemTrait);
    let trait_ident = &item.ident;
    let dispatch_ident = format_ident!("{}Dispatch", trait_ident);
    let handle_ident = format_ident!("{}Handle", trait_ident);
    let request_ident = format_ident!("{}Request", trait_ident);
    let response_ident = format_ident!("{}Response", trait_ident);
    let instance_ident = format_ident!("{}Instance", trait_ident);

    // The authored trait keeps `async fn` as the implementation syntax, but the
    // emitted signature promises a Send future so generated Tasks can store it.
    let mut emitted = item.clone();
    for trait_item in &mut emitted.items {
        let TraitItem::Fn(method) = trait_item else {
            continue;
        };
        if method.sig.asyncness.is_none() {
            continue;
        }
        let ReturnType::Type(_, ty) = &method.sig.output else {
            return syn::Error::new_spanned(
                &method.sig.output,
                "async trait methods must return Result<T, ExtensionError>",
            )
            .to_compile_error()
            .into();
        };
        let ty = ty.clone();
        method.sig.asyncness = None;
        method.sig.output = syn::parse_quote!(
            -> impl ::core::future::Future<Output = #ty> + ::core::marker::Send
        );
    }

    let mut request_variants = Vec::new();
    let mut response_variants = Vec::new();
    let mut handle_methods = Vec::new();
    let mut dispatch_methods = Vec::new();
    let mut bridge_methods = Vec::new();
    let mut process_arms = Vec::new();
    let mut task_arms = Vec::new();
    let mut method_names = Vec::new();
    let mut signatures = Vec::new();

    for trait_item in &item.items {
        let TraitItem::Fn(method) = trait_item else {
            return syn::Error::new_spanned(
                trait_item,
                "teilbar_ext_trait supports functions only; associated types and consts are not allowed",
            )
            .to_compile_error()
            .into();
        };
        match parse_method(method) {
            Ok(parsed) => {
                let Method {
                    ident,
                    wire_args,
                    context,
                    ret,
                    canonical,
                } = parsed;
                signatures.push(canonical);
                let method_name = ident.to_string();
                method_names.push(method_name.clone());

                let request_fields = wire_args.iter().map(|(name, ty)| quote!(#name: #ty));
                let request_variant = if wire_args.is_empty() {
                    quote!(#ident)
                } else {
                    quote!(#ident { #(#request_fields),* })
                };
                request_variants.push(request_variant);
                response_variants.push(quote! {
                    #ident(::core::result::Result<#ret, ::teilbar_ext::ExtensionError>)
                });

                let arg_decls = wire_args.iter().map(|(name, ty)| quote!(#name: #ty));
                let arg_names: Vec<_> = wire_args.iter().map(|(name, _)| name).collect();
                let request_init = if wire_args.is_empty() {
                    quote!(#request_ident::#ident)
                } else {
                    quote!(#request_ident::#ident { #(#arg_names),* })
                };

                // The handle is a wire-only proxy: it never takes a context.
                handle_methods.push(quote! {
                    pub fn #ident(&self #(, #arg_decls)*) -> ::teilbar_ext::Task<
                        ::core::result::Result<#ret, ::teilbar_ext::ExtensionError>
                    > {
                        let request = #request_init;
                        let payload = match ::teilbar_ext::bitcode::serialize(&request) {
                            Ok(payload) => payload,
                            Err(error) => return ::teilbar_ext::Task::ready(Err(
                                ::teilbar_ext::ExtensionError::new(
                                    format!("encode {} request: {error}", #method_name)
                                )
                            )),
                        };
                        let response = self.transport.invoke_task(
                            &self.target,
                            Self::HASH,
                            Self::ABI_VERSION,
                            #method_name,
                            &payload,
                        );
                        ::teilbar_ext::Task::new(async move {
                            let response = response.await?;
                            let response: #response_ident =
                                ::teilbar_ext::bitcode::deserialize::<#response_ident>(&response)
                                    .map_err(|error| ::teilbar_ext::ExtensionError::new(
                                        format!("decode {} response: {error}", #method_name)
                                    ))?;
                            match response {
                                #response_ident::#ident(result) => result,
                                _ => Err(::teilbar_ext::ExtensionError::new(
                                    "response method mismatch"
                                )),
                            }
                        })
                    }
                });

                // Object-safe shadow. Its blanket impl is legal because this
                // trait is local to the contract crate.
                let dispatch_args: Vec<_> = if context.is_some() {
                    let mut args = vec![quote!(__teilbar_cx: ::teilbar_ext::Cx)];
                    args.extend(wire_args.iter().map(|(name, ty)| quote!(#name: #ty)));
                    args
                } else {
                    wire_args
                        .iter()
                        .map(|(name, ty)| quote!(#name: #ty))
                        .collect()
                };
                dispatch_methods.push(quote! {
                    #[allow(non_snake_case)]
                    fn #dispatch_ident(
                        self: ::std::sync::Arc<Self>
                        #(, #dispatch_args)*
                    ) -> ::teilbar_ext::Task<
                        ::core::result::Result<#ret, ::teilbar_ext::ExtensionError>
                    >;
                });

                let bridge_call = match &context {
                    Some(ctx) if ctx.is_ref => {
                        quote!(inner.#ident(&__teilbar_cx #(, #arg_names)*).await)
                    }
                    Some(_) => quote!(inner.#ident(__teilbar_cx #(, #arg_names)*).await),
                    None => quote!(inner.#ident(#(#arg_names)*).await),
                };
                bridge_methods.push(quote! {
                    #[allow(non_snake_case)]
                    fn #dispatch_ident(
                        self: ::std::sync::Arc<Self>
                        #(, #dispatch_args)*
                    ) -> ::teilbar_ext::Task<
                        ::core::result::Result<#ret, ::teilbar_ext::ExtensionError>
                    > {
                        let inner = ::std::sync::Arc::clone(&self);
                        ::teilbar_ext::Task::new(async move { #bridge_call })
                    }
                });

                let pattern = if arg_names.is_empty() {
                    quote!(#request_ident::#ident)
                } else {
                    quote!(#request_ident::#ident { #(#arg_names),* })
                };
                let sync_call = if context.is_some() {
                    quote! {
                        let cx = context.task_cx().ok_or_else(|| {
                            ::teilbar_ext::ExtensionError::new(
                                "async method requires a task runtime"
                            )
                        })?;
                        ::std::sync::Arc::clone(&self.0)
                            .#dispatch_ident(cx #(, #arg_names)*)
                            .await
                    }
                } else {
                    quote! {
                        ::std::sync::Arc::clone(&self.0)
                            .#dispatch_ident(#(#arg_names)*)
                            .await
                    }
                };
                process_arms.push(quote! {
                    #method_name => {
                        let request: #request_ident =
                            ::teilbar_ext::bitcode::deserialize::<#request_ident>(payload)
                                .map_err(|error| ::teilbar_ext::ExtensionError::new(
                                    format!("decode {} request: {error}", #method_name)
                                ))?;
                        match request {
                            #pattern => ::teilbar_ext::block_on(async {
                                let result = { #sync_call };
                                ::teilbar_ext::bitcode::serialize(
                                    &#response_ident::#ident(result)
                                )
                                .map_err(|error| ::teilbar_ext::ExtensionError::new(
                                    format!("encode {} response: {error}", #method_name)
                                ))
                            }),
                            _ => Err(::teilbar_ext::ExtensionError::new(
                                "method payload mismatch"
                            )),
                        }
                    }
                });

                let task_call = if context.is_some() {
                    quote! {
                        let cx = cx.ok_or_else(|| {
                            ::teilbar_ext::ExtensionError::new(
                                "async method requires a task runtime"
                            )
                        })?;
                        inner.#dispatch_ident(cx #(, #arg_names)*).await
                    }
                } else {
                    quote!(inner.#dispatch_ident(#(#arg_names)*).await)
                };
                task_arms.push(quote! {
                    #method_name => {
                        let payload = payload.to_vec();
                        let cx = context.task_cx();
                        let inner = ::std::sync::Arc::clone(&self.0);
                        ::teilbar_ext::Task::new(async move {
                            let request: #request_ident =
                                ::teilbar_ext::bitcode::deserialize::<#request_ident>(&payload)
                                    .map_err(|error| ::teilbar_ext::ExtensionError::new(
                                        format!("decode {} request: {error}", #method_name)
                                    ))?;
                            match request {
                                #pattern => {
                                    let result = { #task_call };
                                    ::teilbar_ext::bitcode::serialize(
                                        &#response_ident::#ident(result)
                                    )
                                    .map_err(|error| ::teilbar_ext::ExtensionError::new(
                                        format!("encode {} response: {error}", #method_name)
                                    ))
                                }
                                _ => Err(::teilbar_ext::ExtensionError::new(
                                    "method payload mismatch"
                                )),
                            }
                        })
                    }
                });
            }
            Err(error) => return error.to_compile_error().into(),
        }
    }

    let hash = hash_signatures(&signatures);

    let expanded = quote! {
        #emitted

        /// Wire request for a generated extension interface.
        #[derive(::teilbar_ext::serde::Serialize, ::teilbar_ext::serde::Deserialize)]
        #[allow(non_camel_case_types)]
        pub enum #request_ident {
            #(#request_variants),*
        }

        /// Wire response for a generated extension interface.
        #[derive(::teilbar_ext::serde::Serialize, ::teilbar_ext::serde::Deserialize)]
        #[allow(non_camel_case_types)]
        pub enum #response_ident {
            #(#response_variants),*
        }

        /// Object-safe shadow of the authored trait, used as the point type.
        #[doc(hidden)]
        pub trait #dispatch_ident: ::core::marker::Send + ::core::marker::Sync {
            #(#dispatch_methods)*
        }

        impl<T: #trait_ident + ::core::marker::Send + ::core::marker::Sync + 'static>
            #dispatch_ident for T
        {
            #(#bridge_methods)*
        }

        /// Generated proxy that calls one remote implementation via RPC.
        #[derive(Clone)]
        pub struct #handle_ident {
            transport: ::teilbar_ext::SharedRpcTransport,
            target: ::teilbar_ext::RemoteTarget,
        }

        impl #handle_ident {
            /// Creates a handle for one remote implementation.
            #[must_use]
            pub fn new(
                transport: ::teilbar_ext::SharedRpcTransport,
                target: ::teilbar_ext::RemoteTarget,
            ) -> Self {
                Self { transport, target }
            }

            /// Structural hash of the interface method signatures.
            pub const HASH: u64 = #hash;
            /// ABI version compiled into this interface.
            pub const ABI_VERSION: u32 = ::teilbar_ext::ABI_VERSION;
            /// Stable method ids in declaration order.
            pub const METHOD_IDS: &'static [&'static str] = &[#(#method_names),*];

            #(#handle_methods)*
        }

        impl ::core::fmt::Debug for #handle_ident {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.debug_struct(stringify!(#handle_ident))
                    .field("hash", &Self::HASH)
                    .field("abi_version", &Self::ABI_VERSION)
                    .field("target", &self.target)
                    .finish_non_exhaustive()
            }
        }

        /// Local wrapper that stores one implementation and erases it for the runtime.
        #[doc(hidden)]
        pub struct #instance_ident<I>(::std::sync::Arc<I>);

        impl<I> ::core::convert::From<I> for #instance_ident<I> {
            fn from(instance: I) -> Self {
                Self(::std::sync::Arc::new(instance))
            }
        }

        impl<I: #trait_ident + ::core::marker::Send + ::core::marker::Sync + 'static>
            ::teilbar_ext::ErasedExtensionInstance for #instance_ident<I>
        {
            fn hash(&self) -> u64 {
                <dyn #dispatch_ident as ::teilbar_ext::ExtensionTrait>::HASH
            }

            fn abi_version(&self) -> u32 {
                <dyn #dispatch_ident as ::teilbar_ext::ExtensionTrait>::ABI_VERSION
            }

            fn process(
                &self,
                context: &::teilbar_ext::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::core::result::Result<Vec<u8>, ::teilbar_ext::ExtensionError> {
                match method {
                    #(#process_arms),*,
                    _ => Err(::teilbar_ext::ExtensionError::new(format!(
                        "unknown {} method: {method}",
                        <dyn #dispatch_ident as ::teilbar_ext::ExtensionTrait>::HASH
                    ))),
                }
            }

            fn process_task(
                &self,
                context: &::teilbar_ext::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::teilbar_ext::Task<
                ::core::result::Result<Vec<u8>, ::teilbar_ext::ExtensionError>,
            > {
                match method {
                    #(#task_arms),*,
                    _ => ::teilbar_ext::Task::ready(Err(
                        ::teilbar_ext::ExtensionError::new(format!(
                            "unknown {} method: {method}",
                            <dyn #dispatch_ident as ::teilbar_ext::ExtensionTrait>::HASH
                        ))
                    )),
                }
            }
        }

        impl ::teilbar_ext::ExtensionTrait for dyn #dispatch_ident {
            type Handle = #handle_ident;
            type Instance<I> = #instance_ident<I>;

            const HASH: u64 = #hash;
            const ABI_VERSION: u32 = ::teilbar_ext::ABI_VERSION;

            fn create_handle(
                transport: ::teilbar_ext::SharedRpcTransport,
                target: ::teilbar_ext::RemoteTarget,
            ) -> Self::Handle {
                #handle_ident::new(transport, target)
            }
        }
    };
    expanded.into()
}

struct ContextArg {
    is_ref: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContextKind {
    Task,
    Extension,
}

struct Method {
    ident: syn::Ident,
    wire_args: Vec<(syn::Ident, Type)>,
    context: Option<ContextArg>,
    ret: Type,
    canonical: String,
}

fn parse_method(method: &TraitItemFn) -> syn::Result<Method> {
    let sig = &method.sig;
    if sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            sig.fn_token,
            "extension trait methods must be async",
        ));
    }
    if sig.unsafety.is_some() || sig.abi.is_some() {
        return Err(syn::Error::new_spanned(
            sig,
            "unsafe and extern trait methods are not supported",
        ));
    }
    if !sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &sig.generics,
            "generic trait methods are not supported",
        ));
    }
    let mut inputs = sig.inputs.iter();
    let Some(FnArg::Receiver(receiver)) = inputs.next() else {
        return Err(syn::Error::new_spanned(
            sig,
            "trait methods must take &self as the first argument",
        ));
    };
    if receiver.reference.is_none() || receiver.mutability.is_some() {
        return Err(syn::Error::new_spanned(
            receiver,
            "only &self receivers are supported",
        ));
    }

    let mut context = None;
    let mut wire_args = Vec::new();
    for input in inputs {
        let FnArg::Typed(PatType { pat, ty, .. }) = input else {
            return Err(syn::Error::new_spanned(input, "unsupported argument"));
        };
        let Pat::Ident(pat) = pat.as_ref() else {
            return Err(syn::Error::new_spanned(
                pat,
                "arguments must be simple identifiers",
            ));
        };
        match context_kind(ty) {
            Some(ContextKind::Extension) => {
                return Err(syn::Error::new_spanned(
                    ty,
                    "async methods must inject Cx, not ExtensionContext",
                ));
            }
            Some(ContextKind::Task) => {
                if context.is_some() || !wire_args.is_empty() {
                    return Err(syn::Error::new_spanned(
                        ty,
                        "the task context must be the first argument after &self",
                    ));
                }
                context = Some(ContextArg {
                    is_ref: matches!(ty.as_ref(), Type::Reference(_)),
                });
            }
            None => {
                wire_args.push((pat.ident.clone(), ty.as_ref().clone()));
            }
        }
    }

    let ret = result_type(&sig.output)?;
    let mut canonical = String::from("asyncfn");
    canonical.push_str(&sig.ident.to_string());
    canonical.push('(');
    for (name, ty) in &wire_args {
        canonical.push_str(&name.to_string());
        canonical.push(':');
        canonical.push_str(&ty.to_token_stream().to_string());
        canonical.push(';');
    }
    canonical.push_str(")->");
    canonical.push_str(&sig.output.to_token_stream().to_string());
    canonical.retain(|c| !c.is_whitespace());
    Ok(Method {
        ident: sig.ident.clone(),
        wire_args,
        context,
        ret,
        canonical,
    })
}

fn context_kind(ty: &Type) -> Option<ContextKind> {
    let elem = match ty {
        Type::Reference(reference) => reference.elem.as_ref(),
        other => other,
    };
    let Type::Path(path) = elem else {
        return None;
    };
    let segment = path.path.segments.last()?;
    match segment.ident.to_string().as_str() {
        "Cx" => Some(ContextKind::Task),
        "ExtensionContext" => Some(ContextKind::Extension),
        _ => None,
    }
}

fn hash_signatures(signatures: &[String]) -> u64 {
    let mut sorted = signatures.to_vec();
    sorted.sort();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for signature in sorted {
        for byte in signature.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub(crate) fn result_type(output: &ReturnType) -> syn::Result<Type> {
    let ReturnType::Type(_, ty) = output else {
        return Err(syn::Error::new_spanned(
            output,
            "trait methods must return Result<T, ExtensionError>",
        ));
    };
    let Type::Path(path) = ty.as_ref() else {
        return Err(syn::Error::new_spanned(ty, "unsupported return type"));
    };
    let Some(segment) = path.path.segments.last() else {
        return Err(syn::Error::new_spanned(ty, "unsupported return type"));
    };
    if segment.ident != "Result" {
        return Err(syn::Error::new_spanned(
            ty,
            "trait methods must return Result",
        ));
    }
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return Err(syn::Error::new_spanned(
            ty,
            "Result must have two type arguments",
        ));
    };
    let mut types = arguments.args.iter().filter_map(|argument| match argument {
        GenericArgument::Type(ty) => Some(ty.clone()),
        _ => None,
    });
    let Some(value) = types.next() else {
        return Err(syn::Error::new_spanned(ty, "missing Result value type"));
    };
    let Some(error) = types.next() else {
        return Err(syn::Error::new_spanned(ty, "missing Result error type"));
    };
    let error_ok = match error {
        Type::Path(ref path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "ExtensionError"),
        _ => false,
    };
    if !error_ok {
        return Err(syn::Error::new_spanned(
            error,
            "Result error must be teilbar_ext::ExtensionError",
        ));
    }
    Ok(value)
}
