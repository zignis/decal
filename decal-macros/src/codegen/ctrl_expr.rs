use super::{
    Tokenize,
    tokenize_children,
};
use crate::IdentGen;
use decal_syntax::{
    CtrlExpr,
    CtrlExprBreak,
    CtrlExprForLoop,
    CtrlExprIf,
    CtrlExprLoop,
    CtrlExprMatch,
    CtrlExprWhile,
    ElseBranch,
    MatchArm,
};
use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens,
    quote,
};
use syn::{
    Token,
    token,
};

impl Tokenize for CtrlExpr {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        match self {
            CtrlExpr::If(expr) => expr.tokenize(ident_gen, parent_token),
            CtrlExpr::Match(expr) => expr.tokenize(ident_gen, parent_token),
            CtrlExpr::Loop(expr) => expr.tokenize(ident_gen, parent_token),
            CtrlExpr::ForLoop(expr) => expr.tokenize(ident_gen, parent_token),
            CtrlExpr::While(expr) => expr.tokenize(ident_gen, parent_token),
            CtrlExpr::Break(expr) => expr.tokenize(ident_gen, parent_token),
        }
    }
}

impl Tokenize for CtrlExprBreak {
    fn tokenize(&self, _ident_gen: &mut IdentGen, _parent_token: Option<&Ident>) -> TokenStream {
        let CtrlExprBreak {
            break_token,
            label,
            semi_token,
        } = self;
        quote! { #break_token #label #semi_token }
    }
}

impl Tokenize for CtrlExprForLoop {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        let CtrlExprForLoop {
            label,
            for_token,
            pat,
            in_token,
            expr,
            body,
        } = self;
        let child_tokens = tokenize_children(&body.items, ident_gen, parent_token);

        quote! {
            #label #for_token #pat #in_token #expr {
                #(#child_tokens)*
            }
        }
    }
}

impl Tokenize for CtrlExprIf {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        let CtrlExprIf {
            if_token,
            cond,
            then_branch,
            else_branch,
        } = self;
        let then_branch_tokens = tokenize_children(&then_branch.items, ident_gen, parent_token);

        let else_tokens = match else_branch {
            Some((else_token, ElseBranch::If(nested_if))) => {
                let nested_else_if_tokens = nested_if.tokenize(ident_gen, parent_token);
                quote! {
                    #else_token #nested_else_if_tokens
                }
            }

            Some((else_token, ElseBranch::Else(else_children))) => {
                let else_branch_tokens =
                    tokenize_children(&else_children.items, ident_gen, parent_token);
                quote! {
                    #else_token {
                        #(#else_branch_tokens)*
                    }
                }
            }

            None => quote! {},
        };

        quote! {
            #if_token #cond {
                #(#then_branch_tokens)*
            }
            #else_tokens
        }
    }
}

impl Tokenize for CtrlExprLoop {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        let CtrlExprLoop {
            label,
            loop_token,
            body,
        } = self;
        let child_tokens = tokenize_children(&body.items, ident_gen, parent_token);

        quote! {
            #label #loop_token {
                #(#child_tokens)*
            }
        }
    }
}

impl Tokenize for CtrlExprMatch {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        let CtrlExprMatch {
            match_token,
            expr,
            brace_token,
            arms,
        } = self;
        let mut tokens = TokenStream::new();
        match_token.to_tokens(&mut tokens);
        expr.to_tokens(&mut tokens);

        brace_token.surround(&mut tokens, |tokens| {
            for (i, arm) in arms.iter().enumerate() {
                arm.tokenize(ident_gen, parent_token).to_tokens(tokens);
                let is_last = i == arms.len() - 1;
                if !is_last && arm.requires_comma() && arm.comma.is_none() {
                    <Token![,]>::default().to_tokens(tokens);
                }
            }
        });

        tokens
    }
}

impl Tokenize for MatchArm {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        let mut tokens = TokenStream::new();
        self.pat.to_tokens(&mut tokens);

        if let Some((if_token, guard)) = &self.guard {
            if_token.to_tokens(&mut tokens);
            guard.to_tokens(&mut tokens);
        }

        self.fat_arrow_token.to_tokens(&mut tokens);

        token::Brace::default().surround(&mut tokens, |tokens| {
            self.body
                .tokenize(ident_gen, parent_token)
                .to_tokens(tokens)
        });

        self.comma.to_tokens(&mut tokens);
        tokens
    }
}

impl Tokenize for CtrlExprWhile {
    fn tokenize(&self, ident_gen: &mut IdentGen, parent_token: Option<&Ident>) -> TokenStream {
        let CtrlExprWhile {
            label,
            while_token,
            cond,
            body,
        } = self;
        let child_tokens = tokenize_children(&body.items, ident_gen, parent_token);

        quote! {
            #label #while_token #cond {
                #(#child_tokens)*
            }
        }
    }
}
