use crate::{
    svg::ResourceIri,
    utils::ElementWriter,
};
use base64::{
    Engine,
    engine::general_purpose::STANDARD as BASE64,
};
use std::{
    fmt::{
        Display,
        Formatter,
    },
    hash::{
        Hash,
        Hasher,
    },
    sync::Arc,
};
use twox_hash::XxHash3_64;

/// The PNG image of a bitmap glyph; defined once and drawn by reference.
#[derive(Debug, Clone)]
pub(crate) struct GlyphImage {
    /// The base64 encoded PNG data shared between clones.
    data: Arc<str>,
    /// The hash of the PNG data.
    hash: u64,
    width: u32,
    height: u32,
}

impl GlyphImage {
    /// Creates a [`GlyphImage`] from PNG data.
    ///
    /// `width` and `height` are the size of the image in pixels.
    pub(crate) fn new(png: &[u8], width: u32, height: u32) -> Self {
        Self {
            data: BASE64.encode(png).into(),
            hash: XxHash3_64::oneshot(png),
            width,
            height,
        }
    }
}

impl Hash for GlyphImage {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
        self.width.hash(state);
        self.height.hash(state);
    }
}

impl PartialEq for GlyphImage {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
            && self.width == other.width
            && self.height == other.height
            // repeated glyphs share their data
            && (Arc::ptr_eq(&self.data, &other.data) || self.data == other.data)
    }
}

impl Eq for GlyphImage {}

impl ResourceIri for GlyphImage {}

impl Display for GlyphImage {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "image")?
            .attr("id", (self.iri(),))?
            .attrs([("width", (self.width,)), ("height", (self.height,))])?
            .attr(
                "href",
                (format_args!("data:image/png;base64,{}", self.data),),
            )?
            .close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders() {
        let image = GlyphImage::new(b"png", 2, 3);
        assert_xml(
            image.to_string(),
            format!(
                r#"<image id="{}" width="2" height="3" href="data:image/png;base64,cG5n" />"#,
                image.iri()
            ),
        );
    }

    #[test]
    fn equal_images_have_same_iri() {
        let a = GlyphImage::new(b"png", 2, 2);
        let b = GlyphImage::new(b"png", 2, 2);
        let c = GlyphImage::new(b"other", 2, 2);

        assert_eq!(a, b);
        assert_eq!(a.iri(), b.iri());
        assert_ne!(a.iri(), c.iri());
    }
}
