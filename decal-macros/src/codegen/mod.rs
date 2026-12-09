mod ctrl_expr;
mod node;

use crate::IdentGen;
use decal_syntax::NodeChild;
use proc_macro2::{
    Ident,
    TokenStream,
};

pub(crate) trait Tokenize {
    /// Emits the code for self.
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream;
}

impl Tokenize for NodeChild {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        match self {
            NodeChild::Node(node) => node.tokenize(ident_gen, parent_token),
            NodeChild::CtrlExpr(expr) => expr.tokenize(ident_gen, parent_token),
        }
    }
}

/// Expands a list of children.
fn tokenize_children(
    children: &[NodeChild],
    ident_gen: &mut IdentGen,
    parent_token: Option<&Ident>,
) -> Vec<TokenStream> {
    children
        .iter()
        .map(|child| child.tokenize(ident_gen, parent_token))
        .collect()
}
