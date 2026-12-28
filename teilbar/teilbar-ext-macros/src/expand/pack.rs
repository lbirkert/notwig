use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, Path, parse_macro_input};

/// Expands one declarative pack function and its embedded config constant.
pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let config: Path = match syn::parse(attr) {
        Ok(path) => path,
        Err(error) => return error.to_compile_error().into(),
    };
    let function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_some() {
        return syn::Error::new_spanned(
            function.sig.fn_token,
            "#[teilbar_ext_pack] entrypoint must not be async",
        )
        .to_compile_error()
        .into();
    }

    quote! {
        const _TEILBAR_PACK_CONFIG: ::teilbar_ext::ExtensionPackConfig = #config;

        #function
    }
    .into()
}
