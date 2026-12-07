//! `#[trace]`: shorthand for `#[tracing::instrument(level = "trace")]`.
//!
//! Extra arguments are forwarded to `instrument`, e.g. `#[trace(skip(grid), ret)]`.
//! The crate using this macro must depend on `tracing`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

#[proc_macro_attribute]
pub fn trace(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr = TokenStream2::from(attr);
    let item = TokenStream2::from(item);

    let args = if attr.is_empty() {
        quote!(level = "trace")
    } else {
        quote!(level = "trace", #attr)
    };

    quote! {
        #[::tracing::instrument(#args)]
        #item
    }
    .into()
}
