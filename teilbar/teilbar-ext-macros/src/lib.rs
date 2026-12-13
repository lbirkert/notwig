//! Procedural macros for defining Teilbar extension packs and interfaces.
//!
//! This crate provides [`teilbar_ext_pack`] for declarative extension packs and
//! [`teilbar_ext_trait`] for typed interface traits. It is re-exported by
//! `teilbar-ext`; extension authors normally use that re-export.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;

mod expand;
mod key_macro;
mod message_macro;
mod point_macro;
mod trait_macro;

use expand::expand_pack;
use key_macro::expand as expand_key;
use point_macro::expand as expand_point;

/// Declares one extension pack.
///
/// ```ignore
/// #[teilbar_ext_pack(PACK)]
/// fn build(pack: &mut ExtensionPack) {
///     pack.defines(HelloPoint);
///     pack.clears(StatusPoint);
///     pack.adds(OtherPoint, || Greeter::default());
///     pack.adds(StatusPoint, || MyStatus::default());
/// }
/// ```
///
/// The closure runs once and records point definitions, typed factories, `set`
/// claims, and unload callbacks. The macro emits the three ABI phases from that
/// single recording. Pack metadata and targets live in `pack.toml`.
#[proc_macro_attribute]
pub fn teilbar_ext_pack(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_pack(attr, item)
}

/// Declares one extension point backed by a generated marker struct.
///
/// ```ignore
/// #[teilbar_ext_point(PACK, Status, count = 1..)]
/// pub struct StatusPoint;
/// ```
///
/// The trait path names a trait annotated with `#[teilbar_ext_trait]`. `count`
/// accepts an integer (exactly N) or a Rust range such as `1..` (one or more).
#[proc_macro_attribute]
pub fn teilbar_ext_point(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_point(attr, item)
}

/// Declares one extension key backed by a generated marker struct.
///
/// ```ignore
/// #[teilbar_ext_key(Command)]
/// pub struct CommandKey<'a>(&'a str);
/// ```
///
/// Keys identify individual extension instances. The key hash replaces the
/// point id and count used by legacy extension points, so several extensions
/// of the same interface can coexist without cardinality errors. Bulk lookups
/// are ordered by key hash.
#[proc_macro_attribute]
pub fn teilbar_ext_key(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_key(attr, item)
}

#[proc_macro_derive(Message)]
pub fn derive_message(item: TokenStream) -> TokenStream {
    message_macro::expand(item)
}

/// Generates the wire protocol and dispatch machinery for an extension trait.
///
/// ```ignore
/// #[teilbar_ext_trait]
/// pub trait Echo {
///     async fn echo(
///         &self,
///         cx: &teilbar_ext::ExtensionContext,
///         value: String,
///     ) -> Result<String, teilbar_ext::ExtensionError>;
/// }
///
/// impl Echo for Echoer {
///     async fn echo(
///         &self,
///         cx: &teilbar_ext::ExtensionContext,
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
