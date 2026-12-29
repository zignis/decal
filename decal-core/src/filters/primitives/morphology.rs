use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::properties,
    primitives::{
        ColorInterpolation,
        FilterInput,
        PositiveF32Pair,
    },
    utils::{
        ElementWriter,
        IsDefault,
    },
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};

/// The morphology operator for [`Morphology`] filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum MorphologyOperator {
    /// Thins the input image.
    #[default]
    Erode,
    /// Fattens the input image.
    Dilate,
}

impl IsDefault for MorphologyOperator {}

/// The morphology filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Morphology {
    pub(crate) input: Option<FilterInput>,
    operator: MorphologyOperator,
    radius: PositiveF32Pair,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(Morphology {
    /// Whether the input gets thinner or thicker.
    "operator" => [operator],
    /// The horizontal and vertical radius of the operation.
    "radius" => [radius],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl Morphology {
    /// Creates a new [`Morphology`] primitive.
    pub(crate) fn new(input: Option<FilterInput>) -> Self {
        Morphology {
            input,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feMorphology")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?
            .attr_if("operator", (self.operator,), !self.operator.is_default())?
            .attr_if("radius", (self.radius,), !self.radius.is_zero())?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Morphology> {
    /// Sets the morphology operator.
    pub fn operator(self, operator: MorphologyOperator) -> Self {
        self.set(|morphology| morphology.operator = operator)
    }

    /// Sets the radius of the morphology operation.
    pub fn radius<T>(self, radius: T) -> Self
    where
        T: Into<PositiveF32Pair>,
    {
        let radius = radius.into();
        self.set(|morphology| morphology.radius = radius)
    }

    /// Sets the color interpolation space used during morphology.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|morphology| morphology.color_interpolation = value)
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
        ctx.morphology(None).x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feMorphology x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.morphology(None);

        assert_xml(ctx.to_string(), r#"<feMorphology result="result-1" />"#);
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        let operator = MorphologyOperator::Dilate;
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.morphology(input)
            .operator(operator)
            .radius((2.5, 3.5))
            .color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feMorphology
    in="{input}"
    operator="{operator}"
    radius="2.5 3.5"
    color-interpolation-filters="{color_interpolation}"
    result="result-1"
/>
"#
            ),
        );
    }
}
