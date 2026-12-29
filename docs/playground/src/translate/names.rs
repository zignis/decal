use super::{
    Translator,
    is_type,
    script_name,
    unsupported,
};
use syn::{
    Lit,
    Path,
    Result,
    ext::IdentExt,
    spanned::Spanned,
};

impl Translator {
    /// Writes a variable / constant.
    pub(super) fn path(&mut self, path: &Path) {
        match path.get_ident() {
            Some(name) if !is_type(name) => {
                self.mark(name.span());
                self.push(&script_name(&name.unraw().to_string()));
            }
            _ => self.constant(path),
        }
    }

    /// Writes a constant or a variant of an enum as a call (because they are
    /// functions in scripts).
    pub(super) fn constant(&mut self, path: &Path) {
        self.mark(path.span());
        self.push(&script_name(&path_name(path)));
        self.push("()");
    }

    pub(super) fn lit(&mut self, lit: &Lit) -> Result<()> {
        self.mark(lit.span());

        match lit {
            Lit::Str(lit) => self.string(&lit.value()),
            Lit::Char(lit) => self.string(&lit.value().to_string()),
            Lit::ByteStr(lit) => self.push(&format!("{:?}", lit.value())),
            Lit::Bool(lit) => self.push(&lit.value.to_string()),
            Lit::Int(lit) if !matches!(lit.suffix(), "f32" | "f64") => {
                self.push(&lit.base10_parse::<i64>()?.to_string());
            }
            Lit::Int(lit) => self.push(&format!("{:?}", lit.base10_parse::<f32>()?)),
            Lit::Float(lit) => self.push(&format!("{:?}", lit.base10_parse::<f32>()?)),
            _ => return Err(unsupported(lit)),
        }

        Ok(())
    }

    pub(super) fn string(&mut self, value: &str) {
        let value = value
            .replace('\\', r"\\")
            .replace('"', r#"\""#)
            .replace('\n', r"\n")
            .replace('\r', r"\r");
        self.push(&format!(r#""{value}""#));
    }
}

/// Returns a path without its modules.
pub(super) fn path_name(path: &Path) -> String {
    let mut segments = path.segments.iter().rev().map(|segment| &segment.ident);
    let name = segments.next().map(IdentExt::unraw);
    let name = name.map(|name| name.to_string()).unwrap_or_default();

    match segments.next() {
        Some(ty) if is_type(ty) => format!("{ty}::{name}"),
        _ => name,
    }
}
