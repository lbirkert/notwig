use proc_macro::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::{
    FnArg, GenericArgument, ItemTrait, Pat, PatType, PathArguments, ReturnType, TraitItem,
    TraitItemFn, Type,
};

pub(crate) fn expand(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item: ItemTrait = syn::parse_macro_input!(item as ItemTrait);
    let trait_ident = &item.ident;
    let handle_ident = format_ident!("{}Handle", trait_ident);
    let request_ident = format_ident!("{}Request", trait_ident);
    let response_ident = format_ident!("{}Response", trait_ident);
    let dispatcher_ident = format_ident!("{}Dispatcher", trait_ident);
    let mut signatures = Vec::new();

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
        method.sig.output = syn::parse_quote!(-> ::notwig_contracts::Task<#ty>);
    }

    let mut request_variants = Vec::new();
    let mut response_variants = Vec::new();
    let mut handle_methods = Vec::new();
    let mut method_names = Vec::new();

    for trait_item in &item.items {
        let TraitItem::Fn(method) = trait_item else {
            return syn::Error::new_spanned(
                trait_item,
                "notwig_ext_trait supports functions only; associated types and consts are not allowed",
            )
            .to_compile_error()
            .into();
        };
        match parse_method(method) {
            Ok(parsed) => {
                let Method {
                    ident,
                    receiver,
                    args,
                    ret,
                    is_async,
                    canonical,
                } = parsed;
                signatures.push(canonical);
                let method_name = ident.to_string();
                let request_fields = args.iter().map(|(name, ty)| quote!(#name: #ty));
                let request_variant = if args.is_empty() {
                    quote!(#ident)
                } else {
                    quote!(#ident { #(#request_fields),* })
                };
                request_variants.push(request_variant);
                response_variants.push(
                    quote!(#ident(::core::result::Result<#ret, ::notwig_contracts::ExtensionError>)),
                );

                let arg_decls = args.iter().map(|(name, ty)| quote!(#name: #ty));
                let request_init = if args.is_empty() {
                    quote!(#request_ident::#ident)
                } else {
                    let fields = args.iter().map(|(name, _)| quote!(#name));
                    quote!(#request_ident::#ident { #(#fields),* })
                };
                if is_async {
                    handle_methods.push(quote! {
                        fn #ident(#receiver #(, #arg_decls)*) -> ::notwig_contracts::Task<
                            ::core::result::Result<#ret, ::notwig_contracts::ExtensionError>
                        > {
                            let request = #request_init;
                            let payload = match ::notwig_contracts::bitcode::serialize(&request) {
                                Ok(payload) => payload,
                                Err(error) => return ::notwig_contracts::Task::ready(Err(
                                    ::notwig_contracts::ExtensionError::new(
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
                            ::notwig_contracts::Task::new(async move {
                                let response = response.await?;
                                let response: #response_ident =
                                    ::notwig_contracts::bitcode::deserialize::<#response_ident>(&response)
                                        .map_err(|error| ::notwig_contracts::ExtensionError::new(
                                            format!("decode {} response: {error}", #method_name)
                                        ))?;
                                match response {
                                    #response_ident::#ident(result) => result,
                                    _ => Err(::notwig_contracts::ExtensionError::new(
                                        "response method mismatch"
                                    )),
                                }
                            })
                        }
                    });
                } else {
                    handle_methods.push(quote! {
                        fn #ident(#receiver #(, #arg_decls)*) -> ::core::result::Result<
                            #ret,
                            ::notwig_contracts::ExtensionError
                        > {
                            let request = #request_init;
                            let payload = ::notwig_contracts::bitcode::serialize(&request)
                                .map_err(|error| ::notwig_contracts::ExtensionError::new(
                                    format!("encode {} request: {error}", #method_name)
                                ))?;
                            let response = self.transport.invoke(
                                &self.target,
                                Self::HASH,
                                Self::ABI_VERSION,
                                #method_name,
                                &payload,
                            )?;
                            let response: #response_ident =
                                ::notwig_contracts::bitcode::deserialize::<#response_ident>(&response)
                                    .map_err(|error| ::notwig_contracts::ExtensionError::new(
                                        format!("decode {} response: {error}", #method_name)
                                    ))?;
                            match response {
                                #response_ident::#ident(result) => result,
                                _ => Err(::notwig_contracts::ExtensionError::new(
                                    "response method mismatch"
                                )),
                            }
                        }
                    });
                }
                method_names.push(method_name);
            }
            Err(error) => return error.to_compile_error().into(),
        }
    }

    let hash = hash_signatures(&signatures);

    let expanded = quote! {
        #emitted

        /// Wire request for a generated extension interface.
        #[derive(::notwig_contracts::serde::Serialize, ::notwig_contracts::serde::Deserialize)]
        #[allow(non_camel_case_types)]
        pub enum #request_ident {
            #(#request_variants),*
        }

        /// Wire response for a generated extension interface.
        #[derive(::notwig_contracts::serde::Serialize, ::notwig_contracts::serde::Deserialize)]
        #[allow(non_camel_case_types)]
        pub enum #response_ident {
            #(#response_variants),*
        }

        /// Generated proxy that implements the annotated trait via RPC.
        #[derive(Clone)]
        pub struct #handle_ident {
            transport: ::notwig_contracts::SharedRpcTransport,
            target: ::notwig_contracts::RemoteTarget,
        }

        impl #handle_ident {
            /// Creates a handle for one remote implementation.
            #[must_use]
            pub fn new(
                transport: ::notwig_contracts::SharedRpcTransport,
                target: ::notwig_contracts::RemoteTarget,
            ) -> Self {
                Self { transport, target }
            }

            /// Structural hash of the interface method signatures.
            pub const HASH: u64 = #hash;
            /// ABI version compiled into this interface.
            pub const ABI_VERSION: u32 = ::notwig_contracts::ABI_VERSION;
            /// Stable method ids in declaration order.
            pub const METHOD_IDS: &'static [&'static str] = &[#(#method_names),*];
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

        impl #trait_ident for #handle_ident {
            #(#handle_methods)*
        }

        /// Server-side dispatcher for a generated extension interface.
        pub trait #dispatcher_ident: Send + Sync {
            /// Dispatches one synchronous method call.
            fn dispatch_extension(
                &self,
                context: &::notwig_contracts::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::core::result::Result<Vec<u8>, ::notwig_contracts::ExtensionError>;

            /// Dispatches one method call as a task.
            fn dispatch_task(
                self: ::std::sync::Arc<Self>,
                context: &::notwig_contracts::ExtensionContext<'_>,
                method: &str,
                payload: &[u8],
            ) -> ::notwig_contracts::Task<
                ::core::result::Result<Vec<u8>, ::notwig_contracts::ExtensionError>,
            >;
        }

        impl ::notwig_contracts::ExtensionTrait for dyn #trait_ident {
            type Handle = #handle_ident;

            const HASH: u64 = #hash;
            const ABI_VERSION: u32 = ::notwig_contracts::ABI_VERSION;

            fn create_handle(
                transport: ::notwig_contracts::SharedRpcTransport,
                target: ::notwig_contracts::RemoteTarget,
            ) -> Self::Handle {
                #handle_ident::new(transport, target)
            }
        }

    };
    expanded.into()
}

struct Method {
    ident: syn::Ident,
    receiver: syn::Receiver,
    args: Vec<(syn::Ident, Type)>,
    ret: Type,
    is_async: bool,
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
    let mut args = Vec::new();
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
        args.push((pat.ident.clone(), ty.as_ref().clone()));
    }
    let ret = result_type(&sig.output)?;
    let mut canonical = String::new();
    canonical.push_str(if sig.asyncness.is_some() {
        "async"
    } else {
        "sync"
    });
    canonical.push_str("fn");
    canonical.push_str(&sig.ident.to_string());
    canonical.push('(');
    for (name, ty) in &args {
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
        receiver: receiver.clone(),
        args,
        ret,
        is_async: sig.asyncness.is_some(),
        canonical,
    })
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

pub(crate) fn is_extension_context(ty: &Type) -> bool {
    is_named_reference(ty, "ExtensionContext")
}

pub(crate) fn is_task_context(ty: &Type) -> bool {
    is_named_reference(ty, "Cx")
}

fn is_named_reference(ty: &Type, name: &str) -> bool {
    let Type::Reference(reference) = ty else {
        return false;
    };
    let Type::Path(path) = reference.elem.as_ref() else {
        return false;
    };
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == name)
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
            "Result error must be notwig_contracts::ExtensionError",
        ));
    }
    Ok(value)
}
