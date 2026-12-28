use decal_syntax::text::{
    StyledTextSpan,
    TextSpanItem,
    TextSpanStyle,
    TextSpans,
};
use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{
    quote,
    quote_spanned,
};
use syn::parse2;

fn expand(tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let TextSpans { items } = match parse2(tokens) {
        Ok(parsed) => parsed,
        Err(err) => return err.to_compile_error(),
    };

    let mixed_site = Span::mixed_site();
    let num_items = items.len();
    let span_expr = items.into_iter().map(expand_item);

    quote_spanned! { mixed_site => {
        use ::decal::builders::{IntoText as _, IntoTextSpan as _};
        let mut text_spans = ::std::vec::Vec::with_capacity(#num_items);
        #(#span_expr)*
        text_spans
    }}
}

/// Adds an item to `text_spans`.
fn expand_item(item: TextSpanItem) -> proc_macro2::TokenStream {
    let mixed_site = Span::mixed_site();

    match item {
        TextSpanItem::Styled(StyledTextSpan { expr, styles, .. }) => {
            let mut expr = quote_spanned! { mixed_site => (#expr).into_text_span() };

            for TextSpanStyle { attr, value, .. } in styles {
                expr = quote! { #expr.#attr(#value) };
            }

            quote_spanned! { mixed_site => text_spans.push(#expr); }
        }
        TextSpanItem::Plain(expr) => {
            quote_spanned! { mixed_site => text_spans.extend((#expr).into_text_spans()); }
        }
    }
}

pub(crate) fn text_impl(input: TokenStream) -> TokenStream {
    let stream = proc_macro2::TokenStream::from(input);
    expand(stream).into()
}
