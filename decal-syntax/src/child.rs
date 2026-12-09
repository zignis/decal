use crate::{
    constants::VALID_NODES,
    ctrl_expr::CtrlExpr,
    node::Node,
};
use proc_macro2::{
    TokenStream,
    TokenTree,
};
use quote::ToTokens;
use syn::{
    Error as SynError,
    Ident,
    Result as SynResult,
    braced,
    parse::{
        Parse,
        ParseStream,
    },
    token,
};

/// A child of a node or of a control flow expression.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub enum NodeChild {
    Node(Node),
    CtrlExpr(CtrlExpr),
}

/// A brace-delimited list of children: `{ child* }`.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct Children {
    pub brace_token: token::Brace,
    pub items: Vec<NodeChild>, // in source order
}

fn is_valid_node(node_name: &Ident) -> bool {
    VALID_NODES.contains(&node_name.to_string().as_str())
}

impl Parse for NodeChild {
    fn parse(input: ParseStream) -> SynResult<Self> {
        // parse control expressions
        if CtrlExpr::peek(input) {
            return Ok(NodeChild::CtrlExpr(input.parse()?));
        }

        // parse DSL nodes
        if input.peek(Ident) && (input.peek2(token::Paren) || input.peek2(token::Brace)) {
            let ident: Ident = input.fork().parse()?;

            if is_valid_node(&ident) {
                Ok(NodeChild::Node(input.parse()?))
            } else {
                Err(SynError::new_spanned(
                    ident.clone(),
                    format!(
                        "`{}` is not a valid node. Expected one of: {}",
                        ident,
                        VALID_NODES.join(", ")
                    ),
                ))
            }
        } else {
            let token: TokenTree = input.parse()?;
            Err(SynError::new_spanned(
                token,
                "unexpected token: not a control expression or a valid node",
            ))
        }
    }
}

impl ToTokens for NodeChild {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            NodeChild::Node(node) => node.to_tokens(tokens),
            NodeChild::CtrlExpr(expr) => expr.to_tokens(tokens),
        }
    }
}

impl Children {
    pub(crate) fn parse_items(input: ParseStream) -> SynResult<Vec<NodeChild>> {
        let mut items = Vec::new();

        while !input.is_empty() {
            items.push(input.parse()?);
        }

        Ok(items)
    }
}

impl Parse for Children {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let content;
        let brace_token = braced!(content in input);

        Ok(Self {
            brace_token,
            items: Self::parse_items(&content)?,
        })
    }
}

impl ToTokens for Children {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.brace_token.surround(tokens, |tokens| {
            for item in &self.items {
                item.to_tokens(tokens);
            }
        });
    }
}
