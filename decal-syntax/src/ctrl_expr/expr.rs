use super::{
    CtrlExprBreak,
    CtrlExprForLoop,
    CtrlExprIf,
    CtrlExprLoop,
    CtrlExprMatch,
    CtrlExprWhile,
};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Error as SynError,
    Lifetime,
    Result as SynResult,
    Token,
    parse::{
        Parse,
        ParseStream,
        Peek,
    },
};

/// A control expression.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub enum CtrlExpr {
    /// `if cond { ... } else { ... }`
    If(CtrlExprIf),
    /// `match expr { ... }`
    Match(CtrlExprMatch),
    /// `'label: loop { ... }`
    Loop(CtrlExprLoop),
    /// `'label: for i in expr { ... }`
    ForLoop(CtrlExprForLoop),
    /// `'label: while cond { ... }`
    While(CtrlExprWhile),
    /// `break 'label;`
    Break(CtrlExprBreak),
}

impl CtrlExpr {
    /// Returns `true` if the input starts with a control flow expression
    pub fn peek(input: ParseStream) -> bool {
        input.peek(Token![if])
            || input.peek(Token![match])
            || input.peek(Token![break])
            || Self::peek_labeled(input, Token![while])
            || Self::peek_labeled(input, Token![loop])
            || Self::peek_labeled(input, Token![for])
    }

    /// Peeks a keyword that may be preceded by a `'label`
    fn peek_labeled(input: ParseStream, keyword: impl Peek + Copy) -> bool {
        input.peek(keyword)
            || (input.peek(Lifetime) && input.peek2(Token![:]) && input.peek3(keyword))
    }
}

impl Parse for CtrlExpr {
    fn parse(input: ParseStream) -> SynResult<Self> {
        if input.peek(Token![if]) {
            Ok(Self::If(input.parse()?))
        } else if input.peek(Token![match]) {
            Ok(Self::Match(input.parse()?))
        } else if input.peek(Token![break]) {
            Ok(Self::Break(input.parse()?))
        } else if Self::peek_labeled(input, Token![while]) {
            Ok(Self::While(input.parse()?))
        } else if Self::peek_labeled(input, Token![loop]) {
            Ok(Self::Loop(input.parse()?))
        } else if Self::peek_labeled(input, Token![for]) {
            Ok(Self::ForLoop(input.parse()?))
        } else {
            Err(SynError::new(
                input.span(),
                "expected a control flow expression",
            ))
        }
    }
}

impl ToTokens for CtrlExpr {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            CtrlExpr::If(expr) => expr.to_tokens(tokens),
            CtrlExpr::Match(expr) => expr.to_tokens(tokens),
            CtrlExpr::Loop(expr) => expr.to_tokens(tokens),
            CtrlExpr::ForLoop(expr) => expr.to_tokens(tokens),
            CtrlExpr::While(expr) => expr.to_tokens(tokens),
            CtrlExpr::Break(expr) => expr.to_tokens(tokens),
        }
    }
}
