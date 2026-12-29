use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::properties,
    primitives::{
        BlendMode,
        ColorInterpolation,
        FilterInput,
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

/// The blend filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Blend {
    pub(crate) input: Option<FilterInput>,
    pub(crate) input2: Option<FilterInput>,
    mode: BlendMode,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(Blend {
    /// How `input` is blended with `input2`.
    "mode" => [mode],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl Blend {
    /// Creates a new [`Blend`] primitive.
    pub(crate) fn new(input: Option<FilterInput>, input2: Option<FilterInput>) -> Self {
        Blend {
            input,
            input2,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feBlend")?
            .write(|out| self.region.fmt(out))?
            .attrs([
                ("in", self.input.map(|x| (x,))),
                ("in2", self.input2.map(|x| (x,))),
            ])?
            .attr_if("mode", (self.mode,), !self.mode.is_default())?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Blend> {
    /// Sets the blend mode used to combine the two inputs.
    pub fn mode(self, mode: BlendMode) -> Self {
        self.set(|blend| blend.mode = mode)
    }

    /// Sets the color interpolation space used during blending.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|blend| blend.color_interpolation = value)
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
        ctx.blend(None, None).x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feBlend x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.blend(None, None);

        assert_xml(ctx.to_string(), r#"<feBlend result="result-1" />"#);
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        let input2 = ctx.source_alpha();
        let mode = BlendMode::Multiply;
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.blend(input, input2)
            .mode(mode)
            .color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feBlend
    in="{input}"
    in2="{input2}"
    mode="{mode}"
    color-interpolation-filters="{color_interpolation}"
    result="result-1"
/>
"#
            ),
        );
    }
}
