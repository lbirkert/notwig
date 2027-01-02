//! Procedural macros for defining Teilbar extension packs and interfaces.
//!
//! This crate provides [`teilbar_ext_pack`] for declarative extension packs,
//! [`teilbar_ext_point`] for fixed extension points, and [`teilbar_ext_key`]
//! for keyed extension traits. It is re-exported by `teilbar-ext`; extension
//! authors normally use that re-export.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;

mod expand;
mod key_macro;
mod point_macro;

use expand::expand_pack;
use key_macro::expand as expand_key;
use point_macro::expand as expand_point;

pub(crate) fn trait_path_hash(path: &syn::Path) -> u64 {
    use quote::ToTokens;

    let text = path.to_token_stream().to_string();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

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
/// The trait path names the extension trait exposed by this point. `count`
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
///
/// #[teilbar_ext_key(App)]
/// pub struct AppKey;
/// ```
///
/// Tuple keys identify individual extension instances. Unit keys identify one
/// fixed implementation of an extension trait. Every extension trait should be
/// paired with a key so callers can address it through `cx.extension(Key)`.
#[proc_macro_attribute]
pub fn teilbar_ext_key(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_key(attr, item)
}
