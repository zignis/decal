use crate::{
    filters::{
        FilterRegion,
        HasFilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::properties,
    primitives::{
        CrossOrigin,
        PreserveAspectRatio,
    },
    svg::ResourceIri,
    utils::{
        ElementWriter,
        Escaped,
        IsDefault,
    },
};
use std::fmt::{
    Display,
    Formatter,
};

/// The image filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
pub struct Image {
    href: String,
    cross_origin: Option<CrossOrigin>,
    preserve_aspect_ratio: PreserveAspectRatio,
    pub(crate) region: FilterRegion,
}

properties!(Image requires ["href"] {
    /// The URL of the image.
    "href" => [href],
    /// Whether credentials are sent when the image is fetched.
    "cross_origin" => [cross_origin],
    /// How the image is scaled and aligned in its region.
    "preserve_aspect_ratio" => [preserve_aspect_ratio],
});

impl Image {
    /// Creates a new [`Image`] primitive.
    pub(crate) fn new(href: &str) -> Self {
        Image {
            href: href.to_string(),
            cross_origin: None,
            preserve_aspect_ratio: PreserveAspectRatio::default(),
            region: FilterRegion::default(),
        }
    }

    /// Returns the href of the image.
    pub(crate) fn href(&self) -> &str {
        &self.href
    }
}

impl HasFilterRegion for Image {
    fn region_mut(&mut self) -> &mut FilterRegion {
        &mut self.region
    }
}

impl ResourceIri for Image {}

impl Display for Image {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "feImage")?
            .write(|out| self.region.fmt(out))?
            .attr("href", (Escaped(&self.href),))?
            .attr("crossorigin", self.cross_origin.map(|x| (x,)))?
            .attr_if(
                "preserveAspectRatio",
                (&self.preserve_aspect_ratio,),
                !self.preserve_aspect_ratio.is_default(),
            )?
            .attr("result", (self.iri(),))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Image> {
    /// Sets the cross-origin policy used when loading the image.
    pub fn cross_origin<T>(mut self, cross_origin: T) -> Self
    where
        T: Into<Option<CrossOrigin>>,
    {
        self.inner.cross_origin = cross_origin.into();
        self
    }

    /// Sets how the image is fitted into its subregion.
    pub fn preserve_aspect_ratio<T>(mut self, value: T) -> Self
    where
        T: Into<Option<PreserveAspectRatio>>,
    {
        self.inner.preserve_aspect_ratio = value.into().unwrap_or_default();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        filters::{
            FilterContext,
            FilterRegionConfig,
        },
        test_utils::assert_xml,
    };

    #[test]
    fn renders_with_filter_region() {
        let ctx = FilterContext::default();
        ctx.image("test")
            .x(0.5)
            .y(0.6)
            .width(110)
            .height(120)
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feImage
    x="0.5"
    y="0.6"
    width="110"
    height="120"
    href="test"
    result="{}"
/>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.image("test").finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(r#"<feImage href="test" result="{}" />"#, node.iri()),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let cross_origin = CrossOrigin::UseCredentials;
        ctx.image("test")
            .cross_origin(cross_origin)
            .preserve_aspect_ratio(PreserveAspectRatio::new().align_none())
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feImage
    href="test"
    crossorigin="{cross_origin}"
    preserveAspectRatio="none meet"
    result="{}"
/>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn escapes_href_only_in_output() {
        let ctx = FilterContext::default();
        ctx.image("a.png?w=1&h=2").finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"<feImage href="a.png?w=1&amp;h=2" result="{}" />"#,
                node.iri()
            ),
        );
    }
}
