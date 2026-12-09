use crate::child::Children;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Label,
    Result as SynResult,
    Token,
    parse::{
        Parse,
        ParseStream,
    },
};

/// A loop expression.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct CtrlExprLoop {
    pub label: Option<Label>,
    pub loop_token: Token![loop],
    pub body: Children,
}

impl Parse for CtrlExprLoop {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            label: input.parse()?,
            loop_token: input.parse()?,
            body: input.parse()?,
        })
    }
}

impl ToTokens for CtrlExprLoop {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.label.to_tokens(tokens);
        self.loop_token.to_tokens(tokens);
        self.body.to_tokens(tokens);
    }
}
