use crate::{
    primitives::write_matrix,
    svg::{
        Iri,
        ResourceIri,
    },
    utils::ElementWriter,
};
use std::{
    fmt::{
        Display,
        Formatter,
        Write,
    },
    hash::{
        Hash,
        Hasher,
    },
    sync::Arc,
};
use twox_hash::XxHash3_64;

/// The SVG group defined once and drawn by reference.
#[derive(Debug, Clone)]
pub(crate) struct Fragment {
    markup: Arc<str>, // because frags can be large, the markup is shared
    hash: u64,        // hashed once
}

impl Fragment {
    /// Creates a [`Fragment`] from SVG markup.
    pub(crate) fn new(markup: String) -> Self {
        Self {
            hash: XxHash3_64::oneshot(markup.as_bytes()),
            markup: markup.into(),
        }
    }
}

impl Hash for Fragment {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
    }
}

impl PartialEq for Fragment {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.markup == other.markup
    }
}

impl Eq for Fragment {}

impl ResourceIri for Fragment {}

impl Display for Fragment {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "g")?
            .attr("id", (self.iri(),))?
            .content(|out| out.write_str(&self.markup))?
            .close()
    }
}

/// Writes a `use` element drawing the resource with the given IRI.
pub(crate) fn write_use<T>(out: &mut T, iri: Iri, transform: usvg::Transform) -> std::fmt::Result
where
    T: Write,
{
    ElementWriter::new(out, "use")?
        .attr("href", (format_args!("#{iri}"),))?
        .write(|out| write_matrix(out, transform))?
        .close()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders() {
        let fragment = Fragment::new(r#"<path d="M0 0" />"#.to_string());
        assert_xml(
            fragment.to_string(),
            format!(r#"<g id="{}"><path d="M0 0" /></g>"#, fragment.iri()),
        );
    }

    #[test]
    fn equal_markup_has_equal_iri() {
        let a = Fragment::new("<g />".to_string());
        let b = Fragment::new("<g />".to_string());
        let c = Fragment::new("<g></g>".to_string());

        assert_eq!(a, b);
        assert_eq!(a.iri(), b.iri());
        assert_ne!(a.iri(), c.iri());
    }

    #[test]
    fn renders_use() {
        let fragment = Fragment::new(String::new());
        let mut out = String::new();
        write_use(
            &mut out,
            fragment.iri(),
            usvg::Transform::from_scale(-1.0, 1.0),
        )
        .unwrap();

        assert_xml(
            out,
            format!(
                r##"<use href="#{}" transform="matrix(-1 0 0 1 0 0)" />"##,
                fragment.iri()
            ),
        );
    }
}
