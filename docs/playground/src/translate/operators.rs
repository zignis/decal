use super::{
    Translator,
    unsupported,
};
use quote::ToTokens;
use syn::{
    Error,
    ExprAssign,
    ExprBinary,
    ExprCast,
    ExprRange,
    ExprUnary,
    RangeLimits,
    Result,
    Type,
    UnOp,
    spanned::Spanned,
};

impl Translator {
    pub(super) fn unary(&mut self, expr: &ExprUnary) -> Result<()> {
        if let UnOp::Deref(_) = expr.op {
            return self.expr(&expr.expr);
        }

        self.push("(");
        self.operator(&expr.op);
        self.expr(&expr.expr)?;
        self.push(")");
        Ok(())
    }

    pub(super) fn binary(&mut self, expr: &ExprBinary) -> Result<()> {
        let operator = expr.op.to_token_stream().to_string();
        let assigns = operator.ends_with('=') && !matches!(&*operator, "==" | "!=" | "<=" | ">=");
        // operators have a different precedence in scripts
        let (open, close) = if assigns { ("", "") } else { ("(", ")") };

        self.push(open);
        self.expr(&expr.left)?;
        self.operator(&expr.op);
        self.expr(&expr.right)?;
        self.push(close);
        Ok(())
    }

    pub(super) fn assign(&mut self, expr: &ExprAssign) -> Result<()> {
        self.expr(&expr.left)?;
        self.operator(&expr.eq_token);
        self.expr(&expr.right)
    }

    pub(super) fn cast(&mut self, expr: &ExprCast) -> Result<()> {
        self.receiver(&expr.expr)?;
        self.push(".");
        self.mark(expr.as_token.span);
        self.push(cast_method(&expr.ty)?);
        self.push("()");
        Ok(())
    }

    pub(super) fn range(&mut self, expr: &ExprRange) -> Result<()> {
        let (Some(start), Some(end)) = (&expr.start, &expr.end) else {
            return Err(unsupported(expr));
        };

        self.in_parens(start)?;
        self.push(match expr.limits {
            RangeLimits::HalfOpen(_) => "..",
            RangeLimits::Closed(_) => "..=",
        });
        self.in_parens(end)
    }

    fn operator(&mut self, operator: &(impl ToTokens + Spanned)) {
        self.push(" ");
        self.mark(operator.span());
        self.push(&operator.to_token_stream().to_string());
        self.push(" ");
    }
}

/// Returns the method that converts a number with `as`.
fn cast_method(ty: &Type) -> Result<&'static str> {
    match &*ty.to_token_stream().to_string() {
        "f32" | "f64" => Ok("to_float"),
        "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
            Ok("to_int")
        }
        _ => Err(Error::new(ty.span(), "only numbers can be cast with `as`")),
    }
}
