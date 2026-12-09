use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Lifetime,
    Result as SynResult,
    Token,
    parse::{
        Parse,
        ParseStream,
    },
};

/// A `break` out of a loop.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct CtrlExprBreak {
    pub break_token: Token![break],
    pub label: Option<Lifetime>,
    pub semi_token: Token![;],
}

impl Parse for CtrlExprBreak {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            break_token: input.parse()?,
            label: input.parse()?,
            semi_token: input.parse()?,
        })
    }
}

impl ToTokens for CtrlExprBreak {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.break_token.to_tokens(tokens);
        self.label.to_tokens(tokens);
        self.semi_token.to_tokens(tokens);
    }
}
