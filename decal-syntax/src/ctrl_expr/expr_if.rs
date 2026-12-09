use crate::child::Children;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Expr,
    Result as SynResult,
    Token,
    parse::{
        Parse,
        ParseStream,
    },
    token,
};

/// A conditional expression.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct CtrlExprIf {
    pub if_token: Token![if],
    pub cond: Box<Expr>,
    pub then_branch: Children,
    pub else_branch: Option<(Token![else], ElseBranch)>,
}

/// The branch following an `else` keyword.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub enum ElseBranch {
    If(Box<CtrlExprIf>),
    Else(Children),
}

impl Parse for CtrlExprIf {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let if_token: Token![if] = input.parse()?;
        let cond = input.call(Expr::parse_without_eager_brace)?;
        let then_branch: Children = input.parse()?;
        let else_branch = if input.peek(Token![else]) {
            let else_token: Token![else] = input.parse()?;
            let lookahead = input.lookahead1();

            if lookahead.peek(Token![if]) {
                Some((else_token, ElseBranch::If(Box::new(input.parse()?))))
            } else if lookahead.peek(token::Brace) {
                Some((else_token, ElseBranch::Else(input.parse()?)))
            } else {
                return Err(lookahead.error());
            }
        } else {
            None
        };

        Ok(Self {
            if_token,
            cond: Box::new(cond),
            then_branch,
            else_branch,
        })
    }
}

impl ToTokens for CtrlExprIf {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.if_token.to_tokens(tokens);
        self.cond.to_tokens(tokens);
        self.then_branch.to_tokens(tokens);

        if let Some((else_token, else_branch)) = &self.else_branch {
            else_token.to_tokens(tokens);
            else_branch.to_tokens(tokens);
        }
    }
}

impl ToTokens for ElseBranch {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            ElseBranch::If(expr) => expr.to_tokens(tokens),
            ElseBranch::Else(children) => children.to_tokens(tokens),
        }
    }
}
