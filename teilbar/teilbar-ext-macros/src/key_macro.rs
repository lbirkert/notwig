use proc_macro::TokenStream;
use quote::quote;
use syn::{Fields, ItemStruct, Path, Type, parse_macro_input};

pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let trait_path: Path = match syn::parse(attr) {
        Ok(path) => path,
        Err(error) => return error.to_compile_error().into(),
    };
    let mut item = parse_macro_input!(item as ItemStruct);
    let hash = crate::trait_path_hash(&trait_path);
    let key_ident = item.ident.clone();
    let trait_path = &trait_path;

    if matches!(item.fields, Fields::Unit) {
        let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
        return quote! {
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
            #item

            impl #impl_generics #key_ident #ty_generics #where_clause {
                /// Stable name of the key family used by bulk lookups.
                pub const KEY_KIND: &'static str =
                    ::core::concat!(::core::module_path!(), "::", ::core::stringify!(#key_ident));

                /// Creates the fixed key.
                #[must_use]
                pub const fn new() -> Self {
                    Self
                }
            }

            impl #impl_generics ::teilbar_ext::ExtensionPoint for #key_ident #ty_generics #where_clause {
                type Interface = dyn #trait_path + ::core::marker::Send + ::core::marker::Sync;

                fn id() -> ::std::string::String {
                    ::std::format!("keykind:{}", Self::KEY_KIND)
                }

                fn target_id(&self) -> ::std::string::String {
                    Self::id()
                }

                fn all_target_id() -> ::core::option::Option<::std::string::String> {
                    ::core::option::Option::Some(Self::id())
                }

                const MIN_COUNT: u32 = 1;
                const MAX_COUNT: ::core::option::Option<u32> = ::core::option::Option::Some(1);
                const HASH: u64 = #hash;
                const ABI_VERSION: u32 = 1;
            }
        }
        .into();
    }

    let Fields::Unnamed(fields) = &mut item.fields else {
        return syn::Error::new_spanned(
            &item,
            "extension keys must be unit structs or tuple structs with one `&str` field",
        )
        .to_compile_error()
        .into();
    };
    if fields.unnamed.len() != 1 {
        return syn::Error::new_spanned(
            &item,
            "extension keys must be unit structs or tuple structs with one `&str` field",
        )
        .to_compile_error()
        .into();
    }
    let field = &mut fields.unnamed[0];
    field.vis = syn::parse_quote!(pub);
    let field_type = field.ty.clone();
    let Type::Reference(reference) = &field_type else {
        return syn::Error::new_spanned(
            &field_type,
            "extension keys must store a borrowed `&str` key",
        )
        .to_compile_error()
        .into();
    };
    if reference.mutability.is_some() || !matches!(*reference.elem, Type::Path(_)) {
        return syn::Error::new_spanned(
            &field_type,
            "extension keys must store an immutable `&str` key",
        )
        .to_compile_error()
        .into();
    }

    let lifetime = &reference.lifetime;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();

    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        #item

        impl #impl_generics #key_ident #ty_generics #where_clause {
            /// Stable name of the key family used by bulk lookups.
            pub const KEY_KIND: &'static str =
                ::core::concat!(::core::module_path!(), "::", ::core::stringify!(#key_ident));

            /// Creates a key for one extension instance.
            #[must_use]
            pub const fn new(value: &#lifetime str) -> Self {
                Self(value)
            }

            /// Returns the raw key string.
            #[must_use]
            pub const fn as_str(&self) -> &#lifetime str {
                self.0
            }

            /// Returns the hash that identifies this extension instance.
            #[must_use]
            pub fn key_hash(&self) -> u64 {
                ::teilbar_ext::extension_key_hash(self.0)
            }
        }

        impl #impl_generics ::teilbar_ext::ExtensionPoint for #key_ident #ty_generics #where_clause {
            type Interface = dyn #trait_path + ::core::marker::Send + ::core::marker::Sync;

            fn id() -> ::std::string::String {
                ::std::format!("keykind:{}", Self::KEY_KIND)
            }

            fn target_id(&self) -> ::std::string::String {
                ::teilbar_ext::extension_key_target(self.0, #hash)
            }

            fn all_target_id() -> ::core::option::Option<::std::string::String> {
                ::core::option::Option::Some(Self::id())
            }

            const MIN_COUNT: u32 = 0;
            const MAX_COUNT: ::core::option::Option<u32> = ::core::option::Option::None;
            const HASH: u64 = #hash;
            const ABI_VERSION: u32 = 1;
        }
    }
    .into()
}
