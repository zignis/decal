use super::{
    Program,
    Translator,
    script_name,
    unsupported,
};
use quote::ToTokens;
use syn::{
    Error,
    Expr,
    FnArg,
    Item,
    ItemFn,
    Local,
    Pat,
    Result,
    Stmt,
    ext::IdentExt,
};

impl Translator {
    pub(super) fn program(&mut self, program: &Program) -> Result<()> {
        match program {
            Program::Tree(tree) => self.scene(tree),
            Program::Statements(stmts) => {
                for stmt in stmts {
                    match stmt {
                        Stmt::Item(Item::Fn(item)) => self.function(item)?,
                        Stmt::Item(Item::Const(item)) => {
                            // functions only see other functions
                            let name = script_name(&item.ident.unraw().to_string());
                            self.push(&format!("fn {name}() {{ "));
                            self.expr(&item.expr)?;
                            self.push(" }\n");
                        }
                        stmt => self.stmt(stmt)?,
                    }
                }

                Ok(())
            }
        }
    }

    fn function(&mut self, item: &ItemFn) -> Result<()> {
        let mut params = Vec::new();

        for param in &item.sig.inputs {
            let FnArg::Typed(param) = param else {
                return Err(unsupported(param));
            };

            // such as `impl Fn(usize) -> Scene`
            if param.ty.to_token_stream().to_string().contains("Fn") {
                self.add_closure(&param.pat);
            }

            params.push(&*param.pat);
        }

        let temps = params.iter().map(|_| self.temp()).collect::<Vec<_>>();
        let name = script_name(&item.sig.ident.unraw().to_string());

        self.mark(item.sig.ident.span());
        self.push(&format!("fn {name}({}) {{\n", temps.join(", ")));

        for (param, temp) in params.into_iter().zip(&temps) {
            self.bind(param, temp)?;
        }

        self.stmts(&item.block.stmts)?;
        self.push("}\n");
        Ok(())
    }

    pub(super) fn stmts(&mut self, stmts: &[Stmt]) -> Result<()> {
        for stmt in stmts {
            self.stmt(stmt)?;
        }

        Ok(())
    }

    fn stmt(&mut self, stmt: &Stmt) -> Result<()> {
        let ended = match stmt {
            Stmt::Local(local) => return self.local(local),
            // every name is in scope and structs become maps
            Stmt::Item(Item::Use(_) | Item::Struct(_)) => return Ok(()),
            Stmt::Item(Item::Fn(item)) => {
                return Err(Error::new(
                    item.sig.ident.span(),
                    "functions can only be defined at the top level in the playground",
                ));
            }
            Stmt::Item(item) => return Err(unsupported(item)),
            Stmt::Expr(expr, semi) => {
                self.expr(expr)?;
                semi.is_some()
            }
            Stmt::Macro(stmt) => {
                self.macro_call(&stmt.mac)?;
                stmt.semi_token.is_some()
            }
        };

        self.push(if ended { ";\n" } else { "\n" });
        Ok(())
    }

    /// Remembers a variable that holds a closure.
    fn add_closure(&mut self, pat: &Pat) {
        if let Pat::Ident(pat) = pat {
            self.closures.insert(pat.ident.unraw().to_string());
        }
    }

    fn local(&mut self, local: &Local) -> Result<()> {
        let Some(init) = &local.init else {
            return self.bind(&local.pat, "()");
        };

        if init.diverge.is_some() {
            return Err(unsupported(local));
        }

        if let Expr::Closure(_) = &*init.expr {
            self.add_closure(&local.pat);
        }

        let value = self.temp();
        self.push(&format!("let {value} = "));
        self.expr(&init.expr)?;
        self.push(";\n");
        self.bind(&local.pat, &value)
    }
}
