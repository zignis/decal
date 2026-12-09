use crate::node::Node;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Result as SynResult,
    parse::{
        Parse,
        ParseStream,
    },
};

/// The contents of a `decal!` macro.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct SceneTree {
    pub root: Node,
}

impl Parse for SceneTree {
    fn parse(input: ParseStream) -> SynResult<Self> {
        Ok(Self {
            root: input.parse()?,
        })
    }
}

impl ToTokens for SceneTree {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.root.to_tokens(tokens);
    }
}
