use super::{
    Tokenize,
    tokenize_children,
};
use crate::IdentGen;
use decal_syntax::{
    MethodCall,
    Node,
    NodeBody,
};
use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use syn::Error as SynError;

impl Tokenize for Node {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        // this is a root node
        if parent_token.is_none() {
            if self.is_scene() {
                return SynError::new_spanned(&self.name, "top-level node most not be a scene")
                    .to_compile_error();
            }

            if self.is_snippet() {
                return SynError::new_spanned(&self.name, "top-level node most not be a snippet")
                    .to_compile_error();
            }
        }

        let scene_ident = Ident::new("main_scene", Span::mixed_site());
        let node_kind_ident = format_ident!("{}", self.name);
        let node_token = ident_gen.uniq(&format!("{}_node", self.name.to_string().to_lowercase()));
        let ctor_args = &self.args;

        // chain method calls for the node
        let method_call_tokens = self
            .methods
            .iter()
            .map(|MethodCall { name, args, .. }| quote! { .#name(#args) });

        let children_tokens = match &self.body {
            Some(NodeBody::Children(children)) => {
                tokenize_children(&children.items, ident_gen, Some(&node_token))
            }
            Some(NodeBody::Snippet(block)) => {
                let stmts = &block.stmts;
                vec![quote! { #(#stmts)* }]
            }
            None => Vec::new(),
        };

        if self.is_snippet() {
            return quote! { #(#children_tokens)* };
        }

        let node_expr = quote! {
            #node_kind_ident::new(#ctor_args)
                #(#method_call_tokens)*
            .finish()
        };

        match parent_token {
            // root node
            None => quote! {
                {
                    use decal::prelude::*;
                    let mut #scene_ident = Scene::new(#node_expr);
                    let mut #node_token = #scene_ident.root_id();
                    #(#children_tokens)*
                    #scene_ident
                }
            },
            // child node
            Some(parent_id) => {
                if self.is_scene() {
                    let args = &self.args;
                    quote! { #scene_ident.append_scene(#parent_id, #args); }
                } else {
                    quote! {
                        let #node_token = #scene_ident.append_child(
                            #parent_id,
                            #node_expr
                        );
                        #(#children_tokens)*
                    }
                }
            }
        }
    }
}
