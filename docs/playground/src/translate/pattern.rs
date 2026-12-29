use super::{
    Translator,
    is_type,
    script_name,
    unsupported,
};
use syn::{
    Expr,
    Pat,
    PatSlice,
    PatTuple,
    PatTupleStruct,
    RangeLimits,
    Result,
    ext::IdentExt,
    spanned::Spanned,
};

impl Translator {
    /// Writes an expression that is `true` if `value` matches the pattern.
    pub(super) fn test(&mut self, pat: &Pat, value: &str) -> Result<()> {
        match pat {
            Pat::Wild(_) => self.push("true"),
            Pat::Ident(pat) if is_type(&pat.ident) => {
                self.push(&format!("{value} == "));
                self.constant(&pat.ident.clone().into());
            }
            Pat::Ident(_) => self.push("true"),
            Pat::Path(pat) => {
                self.push(&format!("{value} == "));
                self.constant(&pat.path);
            }
            Pat::Lit(pat) => {
                self.push(&format!("{value} == "));
                self.lit(&pat.lit)?;
            }
            Pat::Paren(pat) => self.test(&pat.pat, value)?,
            Pat::Reference(pat) => self.test(&pat.pat, value)?,
            Pat::Type(pat) => self.test(&pat.pat, value)?,
            Pat::Or(pat) => {
                self.push("(false");

                for case in &pat.cases {
                    self.push(" || ");
                    self.test(case, value)?;
                }

                self.push(")");
            }
            Pat::Range(pat) => {
                let end = match pat.limits {
                    RangeLimits::HalfOpen(_) => "<",
                    RangeLimits::Closed(_) => "<=",
                };

                self.push("(true");
                self.bound(value, ">=", pat.start.as_deref())?;
                self.bound(value, end, pat.end.as_deref())?;
                self.push(")");
            }
            Pat::Slice(PatSlice { elems, .. }) | Pat::Tuple(PatTuple { elems, .. }) => {
                self.push(&format!("({value}.len() == {}", elems.len()));

                for (i, elem) in elems.iter().enumerate() {
                    self.push(" && ");
                    self.test(elem, &format!("{value}[{i}]"))?;
                }

                self.push(")");
            }
            Pat::TupleStruct(pat) => {
                self.push(&format!("({value} != () && "));
                self.test(some_value(pat)?, value)?;
                self.push(")");
            }
            _ => return Err(unsupported(pat)),
        }

        Ok(())
    }

    /// Declares the variables of a pattern.
    pub(super) fn bind(&mut self, pat: &Pat, value: &str) -> Result<()> {
        match pat {
            Pat::Ident(pat) if is_type(&pat.ident) => Ok(()),
            Pat::Ident(pat) => {
                if pat.subpat.is_some() {
                    return Err(unsupported(pat));
                }

                let name = script_name(&pat.ident.unraw().to_string());
                self.mark(pat.ident.span());
                self.push(&format!("let {name} = {value};\n"));
                Ok(())
            }
            Pat::Paren(pat) => self.bind(&pat.pat, value),
            Pat::Reference(pat) => self.bind(&pat.pat, value),
            Pat::Type(pat) => self.bind(&pat.pat, value),
            Pat::Slice(PatSlice { elems, .. }) | Pat::Tuple(PatTuple { elems, .. }) => {
                self.mark(pat.span());

                for (i, elem) in elems.iter().enumerate() {
                    self.bind(elem, &format!("{value}[{i}]"))?;
                }

                Ok(())
            }
            Pat::TupleStruct(pat) => self.bind(some_value(pat)?, value),
            Pat::Lit(_) | Pat::Or(_) | Pat::Path(_) | Pat::Range(_) | Pat::Wild(_) => Ok(()),
            _ => Err(unsupported(pat)),
        }
    }

    fn bound(&mut self, value: &str, operator: &str, bound: Option<&Expr>) -> Result<()> {
        if let Some(bound) = bound {
            self.push(&format!(" && {value} {operator} "));
            self.expr(bound)?;
        }

        Ok(())
    }
}

/// Returns the pattern inside of `Some`.
fn some_value(pat: &PatTupleStruct) -> Result<&Pat> {
    match pat.elems.first() {
        Some(value) if pat.path.is_ident("Some") => Ok(value),
        _ => Err(unsupported(pat)),
    }
}
