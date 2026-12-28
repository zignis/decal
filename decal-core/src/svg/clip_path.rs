use crate::{
    svg::ResourceIri,
    utils::ElementWriter,
};
use std::fmt::{
    Display,
    Formatter,
};

/// The SVG clip path element.
#[derive(Debug, Hash, Eq, PartialEq, Clone, Default)]
pub(crate) struct ClipPath(String);

impl ClipPath {
    /// Builds a [`ClipPath`] by writing SVG content into a buffer.
    pub(crate) fn build<F>(write_fn: F) -> Result<Self, std::fmt::Error>
    where
        F: FnOnce(&mut String) -> std::fmt::Result,
    {
        let mut data = String::new();
        write_fn(&mut data)?;
        Ok(ClipPath(data))
    }

    /// Builds a [`ClipPath`] from the data of a path.
    pub(crate) fn from_path<F>(write_data: F) -> Result<Self, std::fmt::Error>
    where
        F: FnOnce(&mut String) -> std::fmt::Result,
    {
        Self::build(|out| {
            ElementWriter::new(out, "path")?
                .write_attr("d", write_data)?
                .close()
        })
    }
}

impl ResourceIri for ClipPath {}

impl Display for ClipPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let clip_path = ElementWriter::new(f, "clipPath")?.attr("id", (self.iri(),))?;

        if self.0.is_empty() {
            clip_path.close()
        } else {
            clip_path
                .content(|out| out.write_str(self.0.as_str()))?
                .close()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;
    use std::fmt::Write;

    #[test]
    fn renders() {
        let clip_path = ClipPath::build(|out| out.write_str("content")).unwrap();
        assert_xml(
            clip_path.to_string(),
            format!(r#"<clipPath id="{}">content</clipPath>"#, clip_path.iri()),
        );
    }

    #[test]
    fn renders_without_content() {
        let clip_path = ClipPath::build(|_| Ok(())).unwrap();
        assert_xml(
            clip_path.to_string(),
            format!(r#"<clipPath id="{}" />"#, clip_path.iri()),
        );
    }

    #[test]
    fn renders_path() {
        let clip_path = ClipPath::from_path(|out| out.write_str("data")).unwrap();
        assert_xml(
            clip_path.to_string(),
            format!(
                r#"<clipPath id="{}"><path d="data" /></clipPath>"#,
                clip_path.iri()
            ),
        );
    }
}
