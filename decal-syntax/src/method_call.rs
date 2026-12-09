use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Expr,
    Ident,
    Result as SynResult,
    Token,
    parenthesized,
    parse::{
        Parse,
        ParseStream,
    },
    punctuated::Punctuated,
    token,
};

/// A method call chained onto a node.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct MethodCall {
    pub dot_token: Token![.],
    pub name: Ident,
    pub paren_token: token::Paren,
    pub args: Punctuated<Expr, Token![,]>,
}

impl Parse for MethodCall {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let dot_token = input.parse()?;
        let name = input.parse()?;
        let content;
        let paren_token = parenthesized!(content in input);
        let args = content.parse_terminated(Expr::parse, Token![,])?;

        Ok(Self {
            dot_token,
            name,
            paren_token,
            args,
        })
    }
}

impl ToTokens for MethodCall {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.dot_token.to_tokens(tokens);
        self.name.to_tokens(tokens);
        self.paren_token
            .surround(tokens, |tokens| self.args.to_tokens(tokens));
    }
}
