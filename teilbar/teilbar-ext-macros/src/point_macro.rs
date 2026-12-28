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
    let config = &args.config;
    let local = local_name(point_ident);
    let id = args.id.map_or_else(
        || quote!(::std::format!("{}.{}", #config.id, #local)),
        |id| quote!(::std::string::String::from(#id)),
    );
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

            fn id() -> String {
                #id
            }
            const MIN_COUNT: u32 = #min;
            const MAX_COUNT: ::core::option::Option<u32> = #max;
            const HASH: u64 = <#handle>::HASH;
            const ABI_VERSION: u32 = <#handle>::ABI_VERSION;

            fn create_handle<I>(&self, instance: Self::Instance<I>) -> Self::Handle
            where
                Self::Instance<I>: Into<Self::Handle>,
            {
                Into::<Self::Handle>::into(instance).with_target(self.target_id())
            }

            fn set_trace(
                handle: &mut Self::Handle,
                trace: ::core::option::Option<
                    ::std::sync::Arc<::teilbar_ext::ExtensionCallTrace>
                >,
            ) {
                handle.set_trace(trace);
            }

            fn set_context(
                handle: &mut Self::Handle,
                context: ::core::option::Option<::teilbar_ext::ExtensionContext>,
            ) {
                handle.set_context(context);
            }
        }
    }
    .into()
}

struct Args {
    config: Path,
    trait_path: Path,
    id: Option<String>,
    count: (u32, Option<u32>),
}

impl Parse for Args {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let config: Path = input.parse()?;
        input.parse::<Token![,]>()?;
        let trait_path: Path = input.parse()?;
        let mut id = None;
        let mut count = (0, None);
        while input.parse::<Token![,]>().is_ok() {
            let key: syn::Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            if key == "id" {
                let value: syn::LitStr = input.parse()?;
                id = Some(value.value());
            } else if key == "count" {
                count = parse_count(&input.parse::<Expr>()?)?;
            } else {
                return Err(syn::Error::new_spanned(key, "expected `id` or `count`"));
            }
        }
        if !input.is_empty() {
            return Err(syn::Error::new(input.span(), "unexpected argument"));
        }
        Ok(Self {
            config,
            trait_path,
            id,
            count,
        })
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

fn local_name(point_ident: &syn::Ident) -> String {
    point_ident
        .to_string()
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
        .collect()
}

fn sibling_path(path: &Path, suffix: &str) -> Path {
    let mut path = path.clone();
    if let Some(segment) = path.segments.last_mut() {
        segment.ident = format_ident!("{}{}", segment.ident, suffix);
    }
    path
}
