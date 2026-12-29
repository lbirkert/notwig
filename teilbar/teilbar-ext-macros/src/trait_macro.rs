use proc_macro::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::{
    FnArg, GenericArgument, ItemTrait, Pat, PatType, PathArguments, ReturnType, TraitItem,
    TraitItemFn, Type,
};

pub(crate) fn expand(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item: ItemTrait = syn::parse_macro_input!(item as ItemTrait);
    let trait_ident = &item.ident;
    let contract_ident = format_ident!("{}Contract", trait_ident);
    let visibility = &item.vis;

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
                signatures.push(parsed.canonical);
                method_names.push(method.sig.ident.to_string());
            }
            Err(error) => return error.to_compile_error().into(),
        }
    }

    let hash = hash_signatures(&signatures);

    quote! {
        #item

        /// Structural contract metadata generated for this extension trait.
        #[doc(hidden)]
        #visibility struct #contract_ident;

        impl #contract_ident {
            /// Structural hash of the interface method signatures.
            pub const HASH: u64 = #hash;
            /// ABI version compiled into this interface.
            pub const ABI_VERSION: u32 = 1;
            /// Stable method ids in declaration order.
            pub const METHOD_IDS: &'static [&'static str] = &[#(#method_names),*];
        }
    }
    .into()
}

struct Method {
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
        if !is_extension_context(ty) {
            args.push((pat.ident.clone(), ty.as_ref().clone()));
        }
    }

    let _ret = result_type(&sig.output)?;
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
    Ok(Method { canonical })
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
