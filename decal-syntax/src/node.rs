use crate::{
    child::{
        Children,
        NodeChild,
    },
    constants::ATOMIC_NODES,
    method_call::MethodCall,
};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Block,
    Error as SynError,
    Expr,
    Ident,
    Result as SynResult,
    Token,
    braced,
    parenthesized,
    parse::{
        Parse,
        ParseStream,
    },
    punctuated::Punctuated,
    token,
};

/// A scene node.
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub struct Node {
    pub name: Ident,
    pub paren_token: Option<token::Paren>,
    pub args: Punctuated<Expr, Token![,]>,
    pub body: Option<NodeBody>,
    pub methods: Vec<MethodCall>,
}

/// The brace-delimited body of a [`Node`].
#[derive(Clone)]
#[cfg_attr(feature = "extra-traits", derive(Debug, PartialEq, Eq))]
pub enum NodeBody {
    Children(Children),
    Snippet(Block),
}

impl Node {
    /// Returns `true` if this is a `Scene` node.
    pub fn is_scene(&self) -> bool {
        self.name == "Scene"
    }

    /// Returns `true` if this is a `Snippet` node.
    pub fn is_snippet(&self) -> bool {
        self.name == "Snippet"
    }

    /// Returns the children of the node.
    pub fn children(&self) -> &[NodeChild] {
        match &self.body {
            Some(NodeBody::Children(children)) => &children.items,
            Some(NodeBody::Snippet(_)) | None => &[],
        }
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> SynResult<Self> {
        let name: Ident = input.parse()?;
        let is_scene = name == "Scene";
        let is_snippet = name == "Snippet";

        let (paren_token, args) = if input.peek(token::Paren) {
            let content;
            let paren_token = parenthesized!(content in input);
            (
                Some(paren_token),
                content.parse_terminated(Expr::parse, Token![,])?,
            )
        } else {
            (None, Punctuated::new())
        };

        let body = if input.peek(token::Brace) {
            if ATOMIC_NODES.contains(&name.to_string().as_str()) {
                return Err(input.error("this node cannot contain children"));
            }

            let content;
            let brace_token = braced!(content in input);

            Some(if is_snippet {
                NodeBody::Snippet(Block {
                    brace_token,
                    stmts: content.call(Block::parse_within)?,
                })
            } else {
                NodeBody::Children(Children {
                    brace_token,
                    items: Children::parse_items(&content)?,
                })
            })
        } else if is_snippet {
            return Err(input.error("expected `{` after the `Snippet` node"));
        } else {
            None
        };

        // validate scene node
        if is_scene {
            let has_children = matches!(
                &body,
                Some(NodeBody::Children(children)) if !children.items.is_empty()
            );

            let err_msg = if has_children {
                Some("`Scene` node cannot contain children")
            } else if args.len() != 1 {
                Some("`Scene` node expects a single argument")
            } else {
                None
            };

            if let Some(err_msg) = err_msg {
                return Err(SynError::new_spanned(name, err_msg));
            }
        }

        let mut methods = Vec::new();
        while input.peek(Token![.]) {
            methods.push(input.parse()?);
        }

        Ok(Self {
            name,
            paren_token,
            args,
            body,
            methods,
        })
    }
}

impl ToTokens for Node {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.name.to_tokens(tokens);

        if let Some(paren_token) = &self.paren_token {
            paren_token.surround(tokens, |tokens| self.args.to_tokens(tokens));
        }

        if let Some(body) = &self.body {
            body.to_tokens(tokens);
        }

        for method in &self.methods {
            method.to_tokens(tokens);
        }
    }
}

impl ToTokens for NodeBody {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            NodeBody::Children(children) => children.to_tokens(tokens),
            NodeBody::Snippet(block) => block.to_tokens(tokens),
        }
    }
}
