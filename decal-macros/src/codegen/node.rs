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
    quote,
    quote_spanned,
};
use syn::Error as SynError;

impl Tokenize for Node {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        // this is a root node
        if parent_token.is_none() {
            if self.is_scene() {
                return SynError::new_spanned(&self.name, "top-level node must not be a scene")
                    .to_compile_error();
            }

            if self.is_snippet() {
                return SynError::new_spanned(&self.name, "top-level node must not be a snippet")
                    .to_compile_error();
            }
        }

        let mixed_site = Span::mixed_site();
        let scene_ident = Ident::new("main_scene", mixed_site);
        let node_kind_ident = &self.name;
        let node_token = ident_gen.uniq(&format!("{}_node", self.name.to_string().to_lowercase()));
        let args = &self.args;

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

        let node_expr = quote_spanned! { mixed_site =>
            ::decal::capabilities::Drawable::finish(
                ::decal::builders::#node_kind_ident::new(#args)
                    #(#method_call_tokens)*
            )
        };

        match parent_token {
            // root node
            None => quote_spanned! { mixed_site =>
                {
                    let mut #scene_ident = ::decal::layout::Scene::new(#node_expr);
                    let #node_token = #scene_ident.root_id();
                    #(#children_tokens)*
                    #scene_ident
                }
            },
            // child node
            Some(parent_id) => {
                if self.is_scene() {
                    quote_spanned! { mixed_site => #scene_ident.append_scene(#parent_id, #args); }
                } else {
                    quote_spanned! { mixed_site =>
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
