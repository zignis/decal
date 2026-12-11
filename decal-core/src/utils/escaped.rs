use quick_xml::escape::escape;
use std::fmt::{
    Display,
    Formatter,
};

/// Writes a string with XML special characters escaped.
pub(crate) struct Escaped<'a>(pub(crate) &'a str);

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&escape(self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_special_characters() {
        assert_eq!(
            Escaped(r#"a.png?w=1&h=2"<>'"#).to_string(),
            "a.png?w=1&amp;h=2&quot;&lt;&gt;&apos;"
        );
    }

    #[test]
    fn keeps_plain_strings() {
        assert_eq!(
            Escaped("data:image/png;base64,MN==").to_string(),
            "data:image/png;base64,MN=="
        );
    }
}
