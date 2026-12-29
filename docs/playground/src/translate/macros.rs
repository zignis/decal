use super::{
    Translator,
    script_name,
};
use decal_syntax::text::{
    TextSpanItem,
    TextSpans,
};
use proc_macro2::{
    Delimiter,
    Group,
    TokenTree,
};
use syn::{
    Error,
    Expr,
    ExprLit,
    Ident,
    Lit,
    Macro,
    Result,
    Token,
    ext::IdentExt,
    punctuated::Punctuated,
    spanned::Spanned,
};

impl Translator {
    pub(super) fn macro_call(&mut self, call: &Macro) -> Result<()> {
        let name = call.path.segments.last().map(|name| name.ident.to_string());

        match name.as_deref() {
            Some("decal") => self.scene(&call.parse_body()?),
            Some("text") => self.text(&call.parse_body()?),
            Some("vec") => {
                // has the syntax of an array
                let array = Group::new(Delimiter::Bracket, call.tokens.clone());
                self.expr(&syn::parse2(TokenTree::from(array).into())?)
            }
            Some("format") => self.format(call),
            _ => Err(Error::new(
                call.path.span(),
                "this macro is not supported in the playground",
            )),
        }
    }

    /// Writes the spans of a `text!` macro.
    fn text(&mut self, text: &TextSpans) -> Result<()> {
        self.push("[");

        for item in &text.items {
            match item {
                TextSpanItem::Plain(expr) => self.expr(expr)?,
                TextSpanItem::Styled(span) => {
                    self.mark(span.expr.span());
                    self.push(&script_name("TextSpan::from"));
                    self.push("(");
                    self.expr(&span.expr)?;
                    self.push(")");

                    for style in &span.styles {
                        self.push(".");
                        self.mark(style.attr.span());
                        self.push(&style.attr.unraw().to_string());
                        self.push("(");
                        self.expr(&style.value)?;
                        self.push(")");
                    }
                }
            }

            self.push(", ");
        }

        self.push("]");
        Ok(())
    }

    /// Writes a `format!` macro as the sum of its parts.
    fn format(&mut self, call: &Macro) -> Result<()> {
        let args = call.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)?;
        let mut args = args.iter();

        let Some(Expr::Lit(ExprLit {
            lit: Lit::Str(template),
            ..
        })) = args.next()
        else {
            return Err(Error::new(call.path.span(), "expected a format string"));
        };

        let error = |message| Error::new(template.span(), message);
        // keep escaped braces out of the way
        let text = template.value().replace("{{", "\0").replace("}}", "\x01");

        self.push(r#"("""#);

        for (i, part) in text.split('{').enumerate() {
            let (placeholder, text) = match part.split_once('}') {
                Some(parts) if i > 0 => parts,
                None if i == 0 => ("", part),
                _ => return Err(error("invalid format string")),
            };

            if i > 0 {
                let (name, format) = placeholder.split_once(':').unwrap_or((placeholder, ""));
                self.push(" + format(");

                if name.is_empty() {
                    let Some(value) = args.next() else {
                        return Err(error("a value is missing"));
                    };
                    self.expr(value)?;
                } else {
                    let mut name: Ident = syn::parse_str(name)
                        .map_err(|_| error("only `{}` and `{name}` are supported"))?;
                    name.set_span(template.span());
                    self.path(&name.into());
                }

                self.push(", ");
                self.mark(template.span());
                self.string(format);
                self.push(")");
            }

            self.push(" + ");
            self.string(&text.replace('\0', "{").replace('\x01', "}"));
        }

        self.push(")");
        Ok(())
    }
}
