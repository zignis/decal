use crate::child::NodeChild;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Expr,
    Pat,
    Result as SynResult,
    Token,
    braced,
    parse::{
        Parse,
        ParseStream,
    },
    token,
};

/// A `match` expression.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct CtrlExprMatch {
    pub match_token: Token![match],
    pub expr: Box<Expr>,
    pub brace_token: token::Brace,
    pub arms: Vec<MatchArm>,
}

impl Parse for CtrlExprMatch {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let match_token: Token![match] = input.parse()?;
        let expr = Expr::parse_without_eager_brace(input)?;

        let content;
        let brace_token = braced!(content in input);
        let mut arms = Vec::new();

        while !content.is_empty() {
            arms.push(content.parse()?);
        }

        Ok(Self {
            match_token,
            expr: Box::new(expr),
            brace_token,
            arms,
        })
    }
}

impl ToTokens for CtrlExprMatch {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.match_token.to_tokens(tokens);
        self.expr.to_tokens(tokens);
        self.brace_token.surround(tokens, |tokens| {
            for arm in &self.arms {
                arm.to_tokens(tokens);
            }
        });
    }
}

/// An arm of a [`CtrlExprMatch`].
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct MatchArm {
    pub pat: Pat,
    pub guard: Option<(Token![if], Box<Expr>)>,
    pub fat_arrow_token: Token![=>],
    pub body: NodeChild,
    pub comma: Option<Token![,]>,
}

impl MatchArm {
    /// Returns `true` if a comma is required to separate this arm from the next
    /// one.
    pub fn requires_comma(&self) -> bool {
        matches!(self.body, NodeChild::Node(_))
    }
}

impl Parse for MatchArm {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let pat = Pat::parse_multi_with_leading_vert(input)?;
        let guard = if input.peek(Token![if]) {
            let if_token: Token![if] = input.parse()?;
            let guard: Expr = input.parse()?;
            Some((if_token, Box::new(guard)))
        } else {
            None
        };
        let fat_arrow_token = input.parse()?;
        let body: NodeChild = input.parse()?;
        let comma = if matches!(body, NodeChild::Node(_)) && !input.is_empty() {
            Some(input.parse()?)
        } else {
            input.parse()?
        };

        Ok(Self {
            pat,
            guard,
            fat_arrow_token,
            body,
            comma,
        })
    }
}

impl ToTokens for MatchArm {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.pat.to_tokens(tokens);

        if let Some((if_token, guard)) = &self.guard {
            if_token.to_tokens(tokens);
            guard.to_tokens(tokens);
        }

        self.fat_arrow_token.to_tokens(tokens);
        self.body.to_tokens(tokens);
        self.comma.to_tokens(tokens);
    }
}
