use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::{
        nf32,
        properties,
    },
    primitives::{
        Color,
        FilterInput,
    },
    utils::ElementWriter,
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};
use strict_num::NormalizedF32;

/// The flood filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Flood {
    #[default(Color::rgb(0, 0, 0))]
    color: Color,
    #[default(NormalizedF32::ONE)]
    opacity: NormalizedF32,
    pub(crate) region: FilterRegion,
}

properties!(Flood {
    /// The color.
    "color" => [color],
    /// The opacity of the color.
    "opacity" => [opacity] as Number,
});

impl Flood {
    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feFlood")?
            .write(|out| self.region.fmt(out))?
            .attr("flood-color", (self.color,))?
            .attr_if(
                "flood-opacity",
                self.opacity,
                self.opacity != NormalizedF32::ONE,
            )?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Flood> {
    /// Sets the flood fill color.
    pub fn color(self, color: Color) -> Self {
        self.set(|flood| flood.color = color)
    }

    /// Sets the opacity of the flood fill.
    ///
    /// `0.0` is fully transparent and `1.0` is fully opaque.
    pub fn opacity(self, opacity: f32) -> Self {
        self.set(|flood| flood.opacity = nf32!(opacity))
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
        ctx.flood().x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feFlood
    x="0.5"
    y="0.6"
    width="110"
    height="120"
    flood-color="{}"
    result="result-1"
/>
"#,
                Color::rgb(0, 0, 0)
            ),
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.flood();

        assert_xml(
            ctx.to_string(),
            format!(
                r#"<feFlood flood-color="{}" result="result-1" />"#,
                Color::rgb(0, 0, 0)
            ),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let color = Color::rgb(10, 15, 20);
        ctx.flood().color(color).opacity(0.5);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feFlood
    flood-color="{color}"
    flood-opacity="0.5"
    result="result-1"
/>
"#
            ),
        );
    }
}
