//! Procedural macros for defining Teilbar extension packs and interfaces.
//!
//! This crate provides [`teilbar_ext_pack`] for declarative extension packs and
//! [`teilbar_ext_trait`] for typed interface traits. It is re-exported by
//! `teilbar-ext`; extension authors normally use that re-export.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;

mod expand;
mod trait_macro;

use expand::expand_pack;

/// Declares one extension pack.
///
/// ```ignore
/// #[teilbar_ext_pack]
/// fn build(pack: &mut ExtensionPackBuilder) {
///     pack.define(EP_HELLO);
///     pack.replace(EP_STATUS);
///     pack.add(EP_OTHER, || Greeter::default());
///     pack.add(EP_STATUS, || MyStatus::default());
/// }
/// ```
///
/// The closure runs once and records point definitions, typed factories, `set`
/// claims, and unload callbacks. The macro emits the three ABI phases from that
/// single recording. Pack metadata and targets live in `pack.json`.
#[proc_macro_attribute]
pub fn teilbar_ext_pack(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_pack(attr, item)
}

/// Generates the wire protocol and dispatch machinery for an extension trait.
///
/// ```ignore
/// #[teilbar_ext_trait]
/// pub trait Echo {
///     async fn echo(
///         &self,
///         cx: &teilbar_ext::Cx,
///         value: String,
///     ) -> Result<String, teilbar_ext::ExtensionError>;
/// }
///
/// impl Echo for Echoer {
///     async fn echo(
///         &self,
///         cx: &teilbar_ext::Cx,
///         value: String,
///     ) -> Result<String, teilbar_ext::ExtensionError> {
///         Ok(value)
///     }
/// }
/// ```
///
/// Methods take `&self`, optionally a task context as the first argument, then
/// wire arguments, and return `Result<T, ExtensionError>`. The context and
/// its type are excluded from the wire request and from the interface hash.
/// Implementations only need `impl Trait for Type`; the macro generates a local
/// wrapper and the dispatch glue, so registration takes the implementation
/// directly. Points name the generated object-safe `TraitDispatch` trait.
#[proc_macro_attribute]
pub fn teilbar_ext_trait(attr: TokenStream, item: TokenStream) -> TokenStream {
    trait_macro::expand(attr, item)
}
