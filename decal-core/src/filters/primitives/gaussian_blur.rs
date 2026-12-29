use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::properties,
    primitives::{
        ColorInterpolation,
        EdgeMode,
        FilterInput,
        PositiveF32Pair,
    },
    utils::ElementWriter,
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};

/// The gaussian blur filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct GaussianBlur {
    pub(crate) input: Option<FilterInput>,
    std_deviation: PositiveF32Pair,
    #[default(EdgeMode::None)]
    edge_mode: EdgeMode,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(GaussianBlur {
    /// The horizontal and vertical blur.
    "std_deviation" => [std_deviation],
    /// How the input continues outside its edges.
    "edge_mode" => [edge_mode],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl GaussianBlur {
    /// Creates a new [`GaussianBlur`] primitive.
    pub(crate) fn new(input: Option<FilterInput>) -> Self {
        GaussianBlur {
            input,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feGaussianBlur")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?
            .attr_if(
                "stdDeviation",
                self.std_deviation,
                !self.std_deviation.is_zero(),
            )?
            .attr_if(
                "edgeMode",
                (self.edge_mode,),
                self.edge_mode != EdgeMode::None,
            )?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, GaussianBlur> {
    /// Sets the standard deviation of the gaussian blur.
    pub fn std_deviation<T>(self, std_deviation: T) -> Self
    where
        T: Into<PositiveF32Pair>,
    {
        let std_deviation = std_deviation.into();
        self.set(|blur| blur.std_deviation = std_deviation)
    }

    /// Sets the edge handling mode.
    pub fn edge_mode(self, edge_mode: EdgeMode) -> Self {
        self.set(|blur| blur.edge_mode = edge_mode)
    }

    /// Sets the color interpolation space used during the blur computation.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|blur| blur.color_interpolation = value)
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
        ctx.gaussian_blur(None).x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feGaussianBlur x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.gaussian_blur(None);

        assert_xml(ctx.to_string(), r#"<feGaussianBlur result="result-1" />"#);
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        let edge_mode = EdgeMode::Wrap;
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.gaussian_blur(input)
            .std_deviation((2.5, 3.5))
            .edge_mode(edge_mode)
            .color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feGaussianBlur
    in="{input}"
    stdDeviation="2.5 3.5"
    edgeMode="{edge_mode}"
    color-interpolation-filters="{color_interpolation}"
    result="result-1"
/>
"#
            ),
        );
    }
}
