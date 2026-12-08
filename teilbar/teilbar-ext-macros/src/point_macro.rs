use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Expr, Fields, ItemStruct, Lit, Path, Token, parse::Parse, parse::ParseStream, parse_macro_input,
};

pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as Args);
    let item = parse_macro_input!(item as ItemStruct);
    if !matches!(item.fields, Fields::Unit) {
        return syn::Error::new_spanned(&item, "extension points must be unit structs")
            .to_compile_error()
            .into();
    }

    let point_ident = &item.ident;
    let handle = sibling_path(&args.trait_path, "Handle");
    let instance = sibling_path(&args.trait_path, "Instance");
    let id = generated_id(point_ident);
    let (min, max) = args.count;
    let max = if let Some(value) = max {
        quote!(::core::option::Option::Some(#value))
    } else {
        quote!(::core::option::Option::None)
    };

    quote! {
        #[derive(Debug, Clone, Copy, Default)]
        #item

        impl ::teilbar_ext::ExtensionPoint for #point_ident {
            type Handle = #handle;
            type Instance<I> = #instance<I>;

            const ID: &'static str = #id;
            const MIN_COUNT: u32 = #min;
            const MAX_COUNT: ::core::option::Option<u32> = #max;
            const HASH: u64 = <#handle>::HASH;
            const ABI_VERSION: u32 = <#handle>::ABI_VERSION;

            fn create_handle(
                transport: ::teilbar_ext::SharedRpcTransport,
                target: ::teilbar_ext::RemoteTarget,
            ) -> Self::Handle {
                <#handle>::new(transport, target)
            }
        }
    }
    .into()
}

struct Args {
    trait_path: Path,
    count: (u32, Option<u32>),
}

impl Parse for Args {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let trait_path: Path = input.parse()?;
        let mut count = (0, None);
        if input.parse::<Token![,]>().is_ok() {
            let key: syn::Ident = input.parse()?;
            if key != "count" {
                return Err(syn::Error::new_spanned(key, "expected `count`"));
            }
            input.parse::<Token![=]>()?;
            count = parse_count(&input.parse::<Expr>()?)?;
        }
        if !input.is_empty() {
            return Err(syn::Error::new(input.span(), "unexpected argument"));
        }
        Ok(Self { trait_path, count })
    }
}

fn parse_count(expr: &Expr) -> syn::Result<(u32, Option<u32>)> {
    match expr {
        Expr::Lit(_) => {
            let value = expr_int(expr)?;
            Ok((value, Some(value)))
        }
        Expr::Range(range) => {
            let start = range
                .start
                .as_deref()
                .map(expr_int)
                .transpose()?
                .unwrap_or(0);
            let end = range.end.as_deref().map(expr_int).transpose()?;
            match (&range.limits, end) {
                (syn::RangeLimits::HalfOpen(_), None) => {
                    if range.start.is_some() {
                        Ok((start, None))
                    } else {
                        Ok((0, None))
                    }
                }
                (syn::RangeLimits::HalfOpen(_), Some(end)) => {
                    Ok((start, Some(end.saturating_sub(1))))
                }
                (syn::RangeLimits::Closed(_), Some(end)) => Ok((start, Some(end))),
                (syn::RangeLimits::Closed(_), None) => {
                    Err(syn::Error::new_spanned(expr, "closed range needs an end"))
                }
            }
        }
        _ => Err(syn::Error::new_spanned(
            expr,
            "count must be an integer or a range",
        )),
    }
}

fn expr_int(expr: &Expr) -> syn::Result<u32> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: Lit::Int(value),
            ..
        }) => value.base10_parse::<u32>(),
        _ => Err(syn::Error::new_spanned(expr, "expected an integer")),
    }
}

fn generated_id(point_ident: &syn::Ident) -> syn::LitStr {
    let author = std::env::var("TEILBAR_PACK_AUTHOR").unwrap_or_default();
    let package = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    let trait_name = point_ident.to_string();
    let local: String = trait_name
        .chars()
        .enumerate()
        .flat_map(|(index, character)| {
            if character.is_ascii_uppercase() {
                let lower = character.to_ascii_lowercase();
                if index == 0 {
                    vec![lower]
                } else {
                    vec!['_', lower]
                }
            } else {
                vec![character]
            }
        })
        .collect();
    let id = if author.is_empty() {
        format!("{package}.{local}")
    } else {
        format!("{author}.{package}.{local}")
    };
    syn::LitStr::new(&id, point_ident.span())
}

fn sibling_path(path: &Path, suffix: &str) -> Path {
    let mut path = path.clone();
    if let Some(segment) = path.segments.last_mut() {
        segment.ident = format_ident!("{}{}", segment.ident, suffix);
    }
    path
}
