use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Expr,
    Ident,
    Result as SynResult,
    Token,
    braced,
    parenthesized,
    parse::{
        Parse,
        ParseStream,
    },
    punctuated::Punctuated,
    token,
};

/// The contents of a `text!` macro.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct TextSpans {
    pub items: Punctuated<TextSpanItem, Token![,]>, // in source order
}

/// A single span of a [`TextSpans`] list.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub enum TextSpanItem {
    Plain(Expr),
    Styled(StyledTextSpan),
}

/// A styled text span (`(expr, { attr: value, .. })`).
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct StyledTextSpan {
    pub paren_token: token::Paren,
    pub expr: Expr,
    pub comma_token: Token![,],
    pub brace_token: token::Brace,
    pub styles: Punctuated<TextSpanStyle, Token![,]>,
}

/// A style applied to a [`StyledTextSpan`].
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct TextSpanStyle {
    pub attr: Ident,
    pub colon_token: Token![:],
    pub value: Expr,
}

impl Parse for TextSpans {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            items: Punctuated::parse_terminated(input)?,
        })
    }
}

impl Parse for TextSpanItem {
    fn parse(input: ParseStream) -> SynResult<Self> {
        if input.peek(token::Paren) {
            Ok(Self::Styled(input.parse()?))
        } else {
            Ok(Self::Plain(input.parse()?))
        }
    }
}

impl Parse for StyledTextSpan {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let content;
        let paren_token = parenthesized!(content in input);
        let expr = content.parse()?;
        let comma_token = content.parse()?;
        let styles;
        let brace_token = braced!(styles in content);

        Ok(Self {
            paren_token,
            expr,
            comma_token,
            brace_token,
            styles: Punctuated::parse_terminated(&styles)?,
        })
    }
}

impl Parse for TextSpanStyle {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            attr: input.parse()?,
            colon_token: input.parse()?,
            value: input.parse()?,
        })
    }
}

impl ToTokens for TextSpans {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.items.to_tokens(tokens);
    }
}

impl ToTokens for TextSpanItem {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            TextSpanItem::Plain(expr) => expr.to_tokens(tokens),
            TextSpanItem::Styled(span) => span.to_tokens(tokens),
        }
    }
}

impl ToTokens for StyledTextSpan {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.paren_token.surround(tokens, |tokens| {
            self.expr.to_tokens(tokens);
            self.comma_token.to_tokens(tokens);
            self.brace_token
                .surround(tokens, |tokens| self.styles.to_tokens(tokens));
        });
    }
}

impl ToTokens for TextSpanStyle {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.attr.to_tokens(tokens);
        self.colon_token.to_tokens(tokens);
        self.value.to_tokens(tokens);
    }
}
