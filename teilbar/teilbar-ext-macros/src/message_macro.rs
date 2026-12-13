use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

pub(crate) fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let hashes = match &input.data {
        Data::Enum(data) => {
            data.variants
                .iter()
                .enumerate()
                .map(|(index, variant)| {
                    let variant_name = &variant.ident;
                    let index = u64::try_from(index).unwrap_or(u64::MAX);
                    let pattern = match &variant.fields {
                        Fields::Named(fields) => {
                            let names = fields.named.iter().map(|field| {
                                field.ident.as_ref().expect("named field has an ident")
                            });
                            let names_for_pattern = names.clone();
                            quote! {
                                Self::#variant_name { #(#names_for_pattern),* } => {
                                    #index.hash(&mut hasher);
                                    #(#names.hash(&mut hasher);)*
                                }
                            }
                        }
                        Fields::Unnamed(fields) => {
                            let names = (0..fields.unnamed.len())
                                .map(|index| quote::format_ident!("field_{index}"));
                            let names_for_pattern = names.clone();
                            quote! {
                                Self::#variant_name(#(#names_for_pattern),*) => {
                                    #index.hash(&mut hasher);
                                    #(#names.hash(&mut hasher);)*
                                }
                            }
                        }
                        Fields::Unit => quote! {
                            Self::#variant_name => {
                                #index.hash(&mut hasher);
                            }
                        },
                    };
                    quote! { #pattern }
                })
                .collect::<Vec<_>>()
        }
        Data::Struct(data) => {
            let pattern = match &data.fields {
                Fields::Named(fields) => {
                    let names = fields
                        .named
                        .iter()
                        .map(|field| field.ident.as_ref().expect("named field has an ident"));
                    let names_for_pattern = names.clone();
                    quote! {
                        Self { #(#names_for_pattern),* } => {
                            #(#names.hash(&mut hasher);)*
                        }
                    }
                }
                Fields::Unnamed(fields) => {
                    let names = (0..fields.unnamed.len())
                        .map(|index| quote::format_ident!("field_{index}"));
                    let names_for_pattern = names.clone();
                    quote! {
                        Self(#(#names_for_pattern),*) => {
                            #(#names.hash(&mut hasher);)*
                        }
                    }
                }
                Fields::Unit => quote! { Self => {} },
            };
            vec![quote! { #pattern }]
        }
        Data::Union(_) => {
            return syn::Error::new_spanned(name, "Message cannot be derived for a union")
                .to_compile_error()
                .into();
        }
    };

    quote! {
        impl #impl_generics ::teilbar_ext::Message for #name #ty_generics #where_clause {
            fn message_key(&self) -> ::teilbar_ext::MessageKey {
                use ::std::hash::{Hash, Hasher};
                let mut hasher = ::std::collections::hash_map::DefaultHasher::new();
                match self {
                    #(#hashes)*
                }
                ::teilbar_ext::MessageKey::new(
                    ::std::any::TypeId::of::<Self>(),
                    hasher.finish(),
                )
            }
        }
    }
    .into()
}
