use crate::{
    filters::{
        FilterRegion,
        HasFilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::properties,
    primitives::{
        ColorInterpolation,
        FilterInput,
        PositiveF32Pair,
    },
    svg::ResourceIri,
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
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, SmartDefault)]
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
    pub(crate) fn new() -> Self {
        Morphology::default()
    }
}

impl HasFilterRegion for Morphology {
    fn region_mut(&mut self) -> &mut FilterRegion {
        &mut self.region
    }
}

impl ResourceIri for Morphology {}

impl Display for Morphology {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "feMorphology")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?
            .attr_if("operator", (self.operator,), !self.operator.is_default())?
            .attr_if("radius", (self.radius,), !self.radius.is_zero())?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (self.iri(),))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Morphology> {
    /// Sets the input for the morphology operation.
    pub fn input<T>(mut self, input: T) -> Self
    where
        T: Into<FilterInput>,
    {
        self.inner.input = Some(input.into());
        self
    }

    /// Sets the morphology operator.
    pub fn operator(mut self, operator: MorphologyOperator) -> Self {
        self.inner.operator = operator;
        self
    }

    /// Sets the radius of the morphology operation.
    pub fn radius<T>(mut self, radius: T) -> Self
    where
        T: Into<PositiveF32Pair>,
    {
        self.inner.radius = radius.into();
        self
    }

    /// Sets the color interpolation space used during morphology.
    pub fn color_interpolation(mut self, value: ColorInterpolation) -> Self {
        self.inner.color_interpolation = value;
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
        ctx.morphology()
            .x(0.5)
            .y(0.6)
            .width(110)
            .height(120)
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"<feMorphology x="0.5" y="0.6" width="110" height="120" result="{}" />"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.morphology().finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(r#"<feMorphology result="{}" />"#, node.iri()),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = FilterInput::source_graphic();
        let operator = MorphologyOperator::Dilate;
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.morphology()
            .input(input)
            .operator(operator)
            .radius((2.5, 3.5))
            .color_interpolation(color_interpolation)
            .finish();

        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feMorphology
    in="{input}"
    operator="{operator}"
    radius="2.5 3.5"
    color-interpolation-filters="{color_interpolation}"
    result="{}"
/>
"#,
                node.iri()
            ),
        );
    }
}
