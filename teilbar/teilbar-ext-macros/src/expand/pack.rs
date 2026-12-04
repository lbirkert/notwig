use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemFn, parse_macro_input};

use super::{Phase, expand_load, expand_phase};

/// Expands one declarative pack function into the three ABI phases.
pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "#[teilbar_ext_pack] takes no options; define pack metadata in pack.json",
        )
        .to_compile_error()
        .into();
    }
    let function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_some() {
        return syn::Error::new_spanned(
            function.sig.fn_token,
            "#[teilbar_ext_pack] entrypoint must not be async",
        )
        .to_compile_error()
        .into();
    }

    let entrypoint = &function.sig.ident;
    let preload = format_ident!("__teilbar_pack_preload_{entrypoint}");
    let load = format_ident!("__teilbar_pack_load_{entrypoint}");
    let unload = format_ident!("__teilbar_pack_unload_{entrypoint}");

    let preload_fn: ItemFn = syn::parse_quote! {
        fn #preload(builder: &mut ::teilbar_ext::ExtensionPackBuilder) {
            #entrypoint(builder);
        }
    };
    let load_fn: ItemFn = syn::parse_quote! {
        fn #load(builder: &mut ::teilbar_ext::ExtensionPackBuilder) {
            builder.apply();
        }
    };
    let unload_fn: ItemFn = syn::parse_quote! {
        fn #unload(_context: &mut ::teilbar_ext::UnloadContext) {
            ::teilbar_ext::lifecycle::run_unload();
        }
    };

    let preload_abi: proc_macro2::TokenStream =
        expand_phase(quote!(#preload_fn).into(), Phase::Preload).into();
    let load_abi: proc_macro2::TokenStream = expand_load(quote!(#load_fn).into()).into();
    let unload_abi: proc_macro2::TokenStream =
        expand_phase(quote!(#unload_fn).into(), Phase::Unload).into();

    quote! {
        #function

        #preload_abi
        #load_abi
        #unload_abi
    }
    .into()
}
