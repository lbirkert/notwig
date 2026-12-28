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
    let instance_ident = format_ident!("{}Instance", trait_ident);

    let mut handle_methods = Vec::new();
    let mut dispatch_methods = Vec::new();
    let mut bridge_methods = Vec::new();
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
                    args,
                    context,
                    ret,
                    canonical,
                } = parsed;
                signatures.push(canonical);
                method_names.push(ident.to_string());
                let dispatch_method = format_ident!("__teilbar_dispatch_{}", ident);

                let arg_decls = args.iter().map(|(name, ty)| quote!(#name: #ty));
                let arg_names: Vec<_> = args.iter().map(|(name, _)| name).collect();
                let method_name = ident.to_string();

                let dispatch_args: Vec<_> = if context.is_some() {
                    let mut dispatch = vec![quote!(context: &::teilbar_ext::ExtensionContext)];
                    dispatch.extend(args.iter().map(|(name, ty)| quote!(#name: #ty)));
                    dispatch
                } else {
                    args.iter().map(|(name, ty)| quote!(#name: #ty)).collect()
                };
                dispatch_methods.push(quote! {
                    #[allow(non_snake_case)]
                    fn #dispatch_method(&self #(, #dispatch_args)*)
                        -> ::core::result::Result<#ret, ::teilbar_ext::ExtensionError>;
                });

                let call_args: Vec<_> = if context.is_some() {
                    let mut args = vec![quote!(context)];
                    args.extend(arg_names.iter().map(|name| quote!(#name)));
                    args
                } else {
                    arg_names.iter().map(|name| quote!(#name)).collect()
                };
                bridge_methods.push(quote! {
                    #[allow(non_snake_case)]
                    fn #dispatch_method(&self #(, #dispatch_args)*)
                        -> ::core::result::Result<#ret, ::teilbar_ext::ExtensionError> {
                        self.#ident(#(#call_args),*)
                    }
                });

                let guard = quote! {
                    let _call = self.trace.as_ref().map(|trace| {
                        trace.begin_call(#method_name, &self.target)
                    });
                };
                let invoke = if context.is_some() {
                    quote! {
                        let context = self.context.as_ref().expect(
                            "extension handle used without an extension context"
                        );
                        self.inner.#dispatch_method(context #(, #arg_names)*)
                    }
                } else {
                    quote!(self.inner.#dispatch_method(#(#arg_names)*))
                };
                handle_methods.push(quote! {
                    pub fn #ident(&self #(, #arg_decls)*)
                        -> ::core::result::Result<#ret, ::teilbar_ext::ExtensionError> {
                        #guard
                        #invoke
                    }
                });
            }
            Err(error) => return error.to_compile_error().into(),
        }
    }

    let hash = hash_signatures(&signatures);

    let expanded = quote! {
        #item

        /// Object-safe shadow of the authored trait, used by direct handles.
        #[doc(hidden)]
        pub trait #dispatch_ident: ::core::marker::Send + ::core::marker::Sync {
            #(#dispatch_methods)*
        }

        impl<T: #trait_ident + ::core::marker::Send + ::core::marker::Sync + 'static>
            #dispatch_ident for T
        {
            #(#bridge_methods)*
        }

        /// Direct in-process handle for one extension implementation.
        #[derive(Clone)]
        pub struct #handle_ident {
            inner: ::std::sync::Arc<dyn #dispatch_ident>,
            target: ::std::string::String,
            context: ::core::option::Option<::teilbar_ext::ExtensionContext>,
            trace: ::core::option::Option<
                ::std::sync::Arc<::teilbar_ext::ExtensionCallTrace>
            >,
        }

        impl #handle_ident {
            /// Wraps one concrete implementation.
            #[must_use]
            pub fn new<T>(implementation: T) -> Self
            where
                T: #trait_ident + ::core::marker::Send + ::core::marker::Sync + 'static,
            {
                Self {
                    inner: ::std::sync::Arc::new(implementation),
                    target: ::std::string::String::new(),
                    context: ::core::option::Option::None,
                    trace: ::core::option::Option::None,
                }
            }

            /// Structural hash of the interface method signatures.
            pub const HASH: u64 = #hash;
            /// ABI version compiled into this interface.
            pub const ABI_VERSION: u32 = 1;
            /// Stable method ids in declaration order.
            pub const METHOD_IDS: &'static [&'static str] = &[#(#method_names),*];

            /// Sets the target id used in call traces.
            pub fn set_target(&mut self, target: impl Into<::std::string::String>) {
                self.target = target.into();
            }

            /// Sets the target id used in call traces.
            #[must_use]
            pub fn with_target(mut self, target: impl Into<::std::string::String>) -> Self {
                self.set_target(target);
                self
            }

            /// Attaches the active call trace.
            pub fn set_trace(
                &mut self,
                trace: ::core::option::Option<
                    ::std::sync::Arc<::teilbar_ext::ExtensionCallTrace>
                >,
            ) {
                self.trace = trace;
            }

            /// Attaches the context used to call back into other extensions.
            pub fn set_context(
                &mut self,
                context: ::core::option::Option<::teilbar_ext::ExtensionContext>,
            ) {
                self.context = context;
            }

            /// Returns the target id.
            #[must_use]
            pub fn target(&self) -> &str {
                &self.target
            }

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

        /// Registration wrapper that keeps one implementation alive.
        #[doc(hidden)]
        pub struct #instance_ident<I>(::std::sync::Arc<I>);

        impl<I> ::core::convert::From<I> for #instance_ident<I> {
            fn from(instance: I) -> Self {
                Self(::std::sync::Arc::new(instance))
            }
        }

        impl<I> ::core::convert::From<#instance_ident<I>> for #handle_ident
        where
            I: #trait_ident + ::core::marker::Send + ::core::marker::Sync + 'static,
        {
            fn from(instance: #instance_ident<I>) -> Self {
                Self {
                    inner: instance.0,
                    target: ::std::string::String::new(),
                    context: ::core::option::Option::None,
                    trace: ::core::option::Option::None,
                }
            }
        }
    };
    expanded.into()
}

struct Method {
    ident: syn::Ident,
    args: Vec<(syn::Ident, Type)>,
    context: Option<()>,
    ret: Type,
    canonical: String,
}

fn parse_method(method: &TraitItemFn) -> syn::Result<Method> {
    let sig = &method.sig;
    if sig.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            sig.fn_token,
            "extension trait methods must be synchronous",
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
        if is_extension_context(ty) {
            if context.is_some() || !args.is_empty() {
                return Err(syn::Error::new_spanned(
                    ty,
                    "the extension context must be the first argument after &self",
                ));
            }
            context = Some(());
        } else {
            args.push((pat.ident.clone(), ty.as_ref().clone()));
        }
    }

    let ret = result_type(&sig.output)?;
    let mut canonical = String::from("fn");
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
        args,
        context,
        ret,
        canonical,
    })
}

fn is_extension_context(ty: &Type) -> bool {
    let elem = match ty {
        Type::Reference(reference) => reference.elem.as_ref(),
        other => other,
    };
    let Type::Path(path) = elem else {
        return false;
    };
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "ExtensionContext")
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
