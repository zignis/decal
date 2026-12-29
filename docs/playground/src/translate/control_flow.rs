use super::{
    Translator,
    scene::Parent,
    unsupported,
};
use decal_syntax::{
    CtrlExprIf,
    NodeChild,
};
use syn::{
    Block,
    Expr,
    Pat,
    Result,
};

/// Rust code or a part of a `decal!` tree inside of a control flow expression.
#[derive(Clone, Copy)]
pub(super) enum Body<'a> {
    Block(&'a Block),
    Expr(&'a Expr),
    Nodes(&'a [NodeChild], &'a Parent),
    NodesIf(&'a CtrlExprIf, &'a Parent),
}

/// An arm of a `match`.
pub(super) struct Arm<'a> {
    pub(super) pat: &'a Pat,
    pub(super) guard: Option<&'a Expr>,
    pub(super) body: Body<'a>,
}

impl Translator {
    fn body(&mut self, body: Body) -> Result<()> {
        match body {
            Body::Block(block) => self.stmts(&block.stmts),
            Body::Expr(expr) => self.expr(expr),
            Body::Nodes(nodes, parent) => self.nodes(nodes, parent),
            Body::NodesIf(expr, parent) => self.nodes_if(expr, parent),
        }
    }

    pub(super) fn for_loop(&mut self, pat: &Pat, values: &Expr, body: Body) -> Result<()> {
        let item = self.temp();
        self.push(&format!("for {item} in "));
        self.expr(values)?;
        self.push(" {\n");
        self.bind(pat, &item)?;
        self.body(body)?;
        self.push("}\n");
        Ok(())
    }

    pub(super) fn while_loop(&mut self, condition: &Expr, body: Body) -> Result<()> {
        if let Expr::Let(condition) = condition {
            return Err(unsupported(condition));
        }

        self.push("while ");
        self.expr(condition)?;
        self.push(" {\n");
        self.body(body)?;
        self.push("}\n");
        Ok(())
    }

    pub(super) fn endless_loop(&mut self, body: Body) -> Result<()> {
        self.push("loop {\n");
        self.body(body)?;
        self.push("}\n");
        Ok(())
    }

    pub(super) fn if_else(
        &mut self,
        condition: &Expr,
        body: Body,
        otherwise: Option<Body>,
    ) -> Result<()> {
        self.push("{ ");

        if let Expr::Let(condition) = condition {
            let value = self.temp();
            self.push(&format!("let {value} = "));
            self.expr(&condition.expr)?;
            self.push(";\nif ");
            self.test(&condition.pat, &value)?;
            self.push(" {\n");
            self.bind(&condition.pat, &value)?;
        } else {
            self.push("if ");
            self.expr(condition)?;
            self.push(" {\n");
        }

        self.body(body)?;
        self.push("}");

        if let Some(otherwise) = otherwise {
            self.push(" else {\n");
            self.body(otherwise)?;
            self.push("}");
        }

        self.push(" }");
        Ok(())
    }

    /// Writes a `match` as a chain of `if` expressions.
    pub(super) fn match_arms<'a>(
        &mut self,
        value: &Expr,
        arms: impl Iterator<Item = Arm<'a>>,
    ) -> Result<()> {
        let matched = self.temp();
        self.push(&format!("{{ let {matched} = "));
        self.expr(value)?;
        self.push(";\n");

        for Arm { pat, guard, body } in arms {
            self.push("if ");
            self.test(pat, &matched)?;

            if let Some(guard) = guard {
                // guards can use the variables of the pattern
                self.push(" && ({ ");
                self.bind(pat, &matched)?;
                self.expr(guard)?;
                self.push(" })");
            }

            self.push(" {\n");
            self.bind(pat, &matched)?;
            self.body(body)?;
            self.push("} else ");
        }

        self.push("{} }");
        Ok(())
    }
}
