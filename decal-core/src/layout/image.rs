use crate::{
    layout::RenderContext,
    macros::node_properties,
    primitives::{
        CrossOrigin,
        ViewBox,
    },
    utils::{
        ElementWriter,
        Escaped,
    },
};
use std::fmt::{
    Display,
    Formatter,
    Write,
};
use taffy::Size;

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
enum ImageSourceInner {
    /// Inline SVG content rendered verbatim.
    Svg(String),
    /// External image reference (unescaped).
    #[cfg_attr(feature = "serde", serde(untagged))]
    Href(String),
}

/// The source of an image node.
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ImageSource(ImageSourceInner);

impl Display for ImageSource {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            ImageSourceInner::Href(href) => Escaped(href).fmt(f),
            ImageSourceInner::Svg(svg) => f.write_str(svg),
        }
    }
}

//

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ImageMeta {
    pub(crate) source: ImageSource,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) cross_origin: Option<CrossOrigin>,
}

node_properties!(ImageMeta requires ["source"] {
    Image {
        /// The URL of the image or its SVG markup.
        "source" => [source],
        /// Whether credentials are sent when the image is fetched.
        "cross_origin" => [cross_origin],
    }
});

impl ImageMeta {
    /// Creates a new [`ImageMeta`] instance.
    ///
    /// `width` and `height` are the intrinsic size of the image.
    pub(crate) fn new<S>(source: S, width: f32, height: f32) -> Self
    where
        S: Into<ImageSource>,
    {
        Self {
            source: source.into(),
            width,
            height,
            ..Default::default()
        }
    }

    /// Computes the final size of the image.
    ///
    /// # Note
    /// Aspect ratio is preserved when only a single dimension is constrained.
    pub(crate) fn measure(&self, known_dimensions: Size<Option<f32>>) -> Size<f32> {
        match (known_dimensions.width, known_dimensions.height) {
            (Some(width), Some(height)) => Size { width, height },
            (Some(width), None) => Size {
                width,
                height: (width / self.width.max(1.0)) * self.height,
            },
            (None, Some(height)) => Size {
                width: (height / self.height.max(1.0)) * self.width,
                height,
            },
            (None, None) => Size {
                width: self.width,
                height: self.height,
            },
        }
    }

    /// Renders the image into the output stream.
    pub(crate) fn render<W>(
        &self,
        ctx: &mut RenderContext<W>,
        layout: taffy::Layout,
    ) -> std::fmt::Result
    where
        W: Write,
    {
        let Size { width, height } = layout.size;
        match &self.source.inner() {
            ImageSourceInner::Href(href) => ElementWriter::new(ctx.out, "image")?
                .attr("href", (Escaped(href),))?
                .attrs([("width", width), ("height", height)])?
                .attr("crossorigin", self.cross_origin.map(|x| (x,)))?
                .close(),

            // intrinsic size becomes the view box
            ImageSourceInner::Svg(svg) => ElementWriter::new(ctx.out, "svg")?
                .attrs([("width", width), ("height", height)])?
                .attr_if(
                    "viewBox",
                    (ViewBox::new(0.0, 0.0, self.width, self.height),),
                    self.width > 0.0 && self.height > 0.0,
                )?
                .content(|out| out.write_str(svg))?
                .close(),
        }
    }
}

impl ImageSource {
    /// Creates an [`ImageSource`] referencing an external URL. The URL is
    /// escaped when it is written to the SVG.
    pub fn href<S>(url: S) -> Self
    where
        S: AsRef<str>,
    {
        Self(ImageSourceInner::Href(url.as_ref().to_string()))
    }

    /// Creates an [`ImageSource`] from raw SVG markup. The markup is emitted
    /// as is scaled from the intrinsic size of the image to its laid out size.
    pub fn svg<S>(svg: S) -> Self
    where
        S: AsRef<str>,
    {
        Self(ImageSourceInner::Svg(svg.as_ref().to_string()))
    }

    /// Returns the underlying image source representation.
    fn inner(&self) -> &ImageSourceInner {
        &self.0
    }

    /// Returns the href if this is an external image reference.
    pub fn as_href(&self) -> Option<&str> {
        match &self.0 {
            ImageSourceInner::Href(href) if !href.is_empty() => Some(href.as_str()),
            _ => None,
        }
    }
}

impl Default for ImageSource {
    fn default() -> Self {
        ImageSource::href("")
    }
}

impl<T> From<T> for ImageSource
where
    T: AsRef<str>,
{
    #[inline]
    fn from(value: T) -> Self {
        ImageSource::href(value.as_ref())
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::ImageSource;
    use crate::json::{
        FromJson,
        impl_deserialize,
        read_variant,
        schema::impl_schema,
    };
    use serde::{
        Deserialize,
        de::MapAccess,
    };

    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
    enum Markup {
        /// The markup of an SVG image.
        Svg(String),
    }

    impl_deserialize!([] ImageSource);

    impl FromJson for ImageSource {
        const EXPECTED: &'static str = r#"a URL or an object like { "svg": "<path />" }"#;

        fn from_text(url: &str) -> Option<Self> {
            Some(Self::href(url))
        }

        fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
        where
            A: MapAccess<'de>,
        {
            let Markup::Svg(markup) = read_variant(object)?;
            Ok(Self::svg(markup))
        }
    }

    impl_schema!(inline [] ImageSource, |generator| json_schema!({
        "anyOf": [{ "type": "string" }, generator.subschema_for::<Markup>()],
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_href_unescaped() {
        let source = ImageSource::href("a.png?w=1&h=2");
        assert_eq!(source.as_href(), Some("a.png?w=1&h=2"));
    }

    #[test]
    fn escapes_href_when_written() {
        let source = ImageSource::href("a.png?w=1&h=2");
        assert_eq!(source.to_string(), "a.png?w=1&amp;h=2");
    }
}
