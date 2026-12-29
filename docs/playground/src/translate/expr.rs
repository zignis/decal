use super::{
    Translator,
    control_flow::{
        Arm,
        Body,
    },
    names::path_name,
    script_name,
    unsupported,
};
use quote::ToTokens;
use syn::{
    Expr,
    ExprCall,
    ExprClosure,
    ExprField,
    ExprIndex,
    ExprMethodCall,
    ExprRepeat,
    ExprStruct,
    Member,
    Pat,
    Result,
    ext::IdentExt,
    spanned::Spanned,
};

/// Splits the guard from the pattern of an arm.
fn match_arm(arm: &syn::Arm) -> Arm<'_> {
    let body = Body::Expr(&arm.body);

    match &arm.pat {
        Pat::Guard(guarded) => Arm {
            pat: &guarded.pat,
            guard: Some(&guarded.guard),
            body,
        },
        pat => Arm {
            pat,
            guard: None,
            body,
        },
    }
}

impl Translator {
    pub(super) fn expr(&mut self, expr: &Expr) -> Result<()> {
        match expr {
            Expr::Lit(expr) => self.lit(&expr.lit),
            Expr::Path(expr) if expr.qself.is_none() => {
                self.path(&expr.path);
                Ok(())
            }
            Expr::Macro(expr) => self.macro_call(&expr.mac),
            Expr::Group(expr) => self.expr(&expr.expr),
            // scripts copy values
            Expr::Reference(expr) if expr.mutability.is_none() => self.expr(&expr.expr),

            Expr::Paren(expr) => self.in_parens(&expr.expr),
            Expr::Unary(expr) => self.unary(expr),
            Expr::Binary(expr) => self.binary(expr),
            Expr::Assign(expr) => self.assign(expr),
            Expr::Cast(expr) => self.cast(expr),
            Expr::Range(expr) => self.range(expr),

            Expr::Tuple(expr) if expr.elems.is_empty() => {
                self.push("()");
                Ok(())
            }
            Expr::Tuple(expr) => self.array(&expr.elems),
            Expr::Array(expr) => self.array(&expr.elems),
            Expr::Repeat(expr) => self.repeat(expr),
            Expr::Struct(expr) => self.structure(expr),
            Expr::Field(expr) => self.field(expr),
            Expr::Index(expr) => self.index(expr),

            Expr::Call(expr) => self.call(expr),
            Expr::MethodCall(expr) => self.method_call(expr),
            Expr::Closure(expr) => self.closure(expr),

            Expr::Block(expr) if expr.label.is_none() => {
                self.push("{\n");
                self.stmts(&expr.block.stmts)?;
                self.push("}");
                Ok(())
            }
            Expr::If(expr) => {
                let otherwise = expr.else_branch.as_ref().map(|(_, expr)| Body::Expr(expr));
                self.if_else(&expr.cond, Body::Block(&expr.then_branch), otherwise)
            }
            Expr::Match(expr) => self.match_arms(&expr.expr, expr.arms.iter().map(match_arm)),
            Expr::ForLoop(expr) => {
                self.check_label(&expr.label)?;
                self.for_loop(&expr.pat, &expr.expr, Body::Block(&expr.body))
            }
            Expr::While(expr) => {
                self.check_label(&expr.label)?;
                self.while_loop(&expr.cond, Body::Block(&expr.body))
            }
            Expr::Loop(expr) => {
                self.check_label(&expr.label)?;
                self.endless_loop(Body::Block(&expr.body))
            }

            Expr::Return(expr) => self.jump("return", expr.expr.as_deref()),
            Expr::Break(expr) => {
                self.check_label(&expr.label)?;
                self.jump("break", expr.expr.as_deref())
            }
            Expr::Continue(expr) => {
                self.check_label(&expr.label)?;
                self.jump("continue", None)
            }

            _ => Err(unsupported(expr)),
        }
    }

    pub(super) fn in_parens(&mut self, expr: &Expr) -> Result<()> {
        self.push("(");
        self.expr(expr)?;
        self.push(")");
        Ok(())
    }

    /// Writes comma-separated expressions.
    pub(super) fn list<'a>(&mut self, exprs: impl IntoIterator<Item = &'a Expr>) -> Result<()> {
        for expr in exprs {
            self.expr(expr)?;
            self.push(", ");
        }

        Ok(())
    }

    /// Writes a value followed by a method, a field or an index.
    pub(super) fn receiver(&mut self, expr: &Expr) -> Result<()> {
        let is_place = matches!(
            expr,
            Expr::Call(_) | Expr::Field(_) | Expr::Index(_) | Expr::MethodCall(_) | Expr::Path(_)
        );

        if is_place {
            return self.expr(expr);
        }

        self.in_parens(expr)
    }

    fn jump(&mut self, keyword: &str, value: Option<&Expr>) -> Result<()> {
        self.push(keyword);

        if let Some(value) = value {
            self.push(" ");
            self.expr(value)?;
        }

        Ok(())
    }

    fn call(&mut self, expr: &ExprCall) -> Result<()> {
        let function = match &*expr.func {
            Expr::Path(function) if function.qself.is_none() => Some(path_name(&function.path)),
            _ => None,
        };

        match function {
            Some(name) if self.closures.contains(&name) => {
                self.mark(expr.func.span());
                self.push(&script_name(&name));
                self.push(".call");
            }
            Some(name) => {
                self.mark(expr.func.span());
                self.push(&script_name(&name));
            }
            None => {
                self.receiver(&expr.func)?;
                self.push(".call");
            }
        }

        self.push("(");
        self.list(&expr.args)?;
        self.push(")");
        Ok(())
    }

    fn closure(&mut self, expr: &ExprClosure) -> Result<()> {
        let temps = expr.inputs.iter().map(|_| self.temp()).collect::<Vec<_>>();
        self.push(&format!("|{}| {{\n", temps.join(", ")));

        for (param, temp) in expr.inputs.iter().zip(&temps) {
            self.bind(param, temp)?;
        }

        self.expr(&expr.body)?;
        self.push(" }");
        Ok(())
    }

    fn array<'a>(&mut self, exprs: impl IntoIterator<Item = &'a Expr>) -> Result<()> {
        self.push("[");
        self.list(exprs)?;
        self.push("]");
        Ok(())
    }

    fn repeat(&mut self, expr: &ExprRepeat) -> Result<()> {
        self.push("repeat(");
        self.expr(&expr.expr)?;
        self.push(", ");
        self.expr(&expr.len)?;
        self.push(")");
        Ok(())
    }

    fn structure(&mut self, expr: &ExprStruct) -> Result<()> {
        if let Some(rest) = &expr.rest {
            return Err(unsupported(rest));
        }

        self.push("#{");
        for field in &expr.fields {
            let name = field.member.to_token_stream().to_string();
            self.push(&format!("{name:?}: "));
            self.expr(&field.expr)?;
            self.push(", ");
        }
        self.push("}");
        Ok(())
    }

    fn field(&mut self, expr: &ExprField) -> Result<()> {
        self.receiver(&expr.base)?;
        self.mark(expr.member.span());

        match &expr.member {
            Member::Named(name) => self.push(&format!("[{:?}]", name.to_string())),
            Member::Unnamed(field) => self.push(&format!("[{}]", field.index)),
        }

        Ok(())
    }

    fn index(&mut self, expr: &ExprIndex) -> Result<()> {
        self.receiver(&expr.expr)?;
        self.mark(expr.index.span());
        self.push("[");
        self.expr(&expr.index)?;
        self.push("]");
        Ok(())
    }

    fn method_call(&mut self, expr: &ExprMethodCall) -> Result<()> {
        self.receiver(&expr.receiver)?;
        self.push(".");
        self.mark(expr.method.span());
        self.push(&expr.method.unraw().to_string());
        self.push("(");
        self.list(&expr.args)?;
        self.push(")");
        Ok(())
    }
}
