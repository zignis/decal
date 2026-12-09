use decal_syntax::text::{
    StyledTextSpan,
    TextSpanItem,
    TextSpanStyle,
    TextSpans,
};
use proc_macro::TokenStream;
use quote::quote;
use syn::parse2;

fn expand(tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let TextSpans { items } = match parse2(tokens) {
        Ok(parsed) => parsed,
        Err(err) => return err.to_compile_error(),
    };

    let num_items = items.len();
    let span_expr = items.into_iter().map(|item| match item {
        TextSpanItem::Styled(StyledTextSpan { expr, styles, .. }) => {
            let mut expr = quote! {
                decal::prelude::TextSpan::from(#expr.into_text_span())
            };

            for TextSpanStyle { attr, value, .. } in styles {
                expr = quote! { #expr.#attr(#value) };
            }

            quote! { text_spans.push(#expr); }
        }
        TextSpanItem::Plain(expr) => quote! { text_spans.extend(#expr.into_text_spans()); },
    });

    quote! {{
        let mut text_spans = Vec::with_capacity(#num_items);
        #(#span_expr)*
        text_spans
    }}
}

pub(crate) fn text_impl(input: TokenStream) -> TokenStream {
    let stream = proc_macro2::TokenStream::from(input);
    expand(stream).into()
}
