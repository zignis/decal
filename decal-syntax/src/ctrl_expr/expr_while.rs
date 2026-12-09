use crate::child::Children;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Expr,
    Label,
    Result as SynResult,
    Token,
    parse::{
        Parse,
        ParseStream,
    },
};

/// A `while` loop.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct CtrlExprWhile {
    pub label: Option<Label>,
    pub while_token: Token![while],
    pub cond: Box<Expr>,
    pub body: Children,
}

impl Parse for CtrlExprWhile {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            label: input.parse()?,
            while_token: input.parse()?,
            cond: Box::new(Expr::parse_without_eager_brace(input)?),
            body: input.parse()?,
        })
    }
}

impl ToTokens for CtrlExprWhile {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.label.to_tokens(tokens);
        self.while_token.to_tokens(tokens);
        self.cond.to_tokens(tokens);
        self.body.to_tokens(tokens);
    }
}
