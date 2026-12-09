use crate::child::Children;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Expr,
    Label,
    Pat,
    Result as SynResult,
    Token,
    parse::{
        Parse,
        ParseStream,
    },
};

/// A `for` loop.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct CtrlExprForLoop {
    pub label: Option<Label>,
    pub for_token: Token![for],
    pub pat: Box<Pat>,
    pub in_token: Token![in],
    pub expr: Box<Expr>,
    pub body: Children,
}

impl Parse for CtrlExprForLoop {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            label: input.parse()?,
            for_token: input.parse()?,
            pat: Box::new(Pat::parse_multi_with_leading_vert(input)?),
            in_token: input.parse()?,
            expr: Box::new(input.call(Expr::parse_without_eager_brace)?),
            body: input.parse()?,
        })
    }
}

impl ToTokens for CtrlExprForLoop {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.label.to_tokens(tokens);
        self.for_token.to_tokens(tokens);
        self.pat.to_tokens(tokens);
        self.in_token.to_tokens(tokens);
        self.expr.to_tokens(tokens);
        self.body.to_tokens(tokens);
    }
}
