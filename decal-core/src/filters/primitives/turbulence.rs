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

/// The type of the turbulence function used by the [`Turbulence`] filter
/// primitive.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "camelCase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum TurbulenceType {
    /// The standard turbulence function.
    #[default]
    Turbulence,
    /// The fractal noise variant.
    FractalNoise,
}

impl IsDefault for TurbulenceType {}

/// The turbulence filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Turbulence {
    base_freq: PositiveF32Pair,
    #[default(1)]
    num_octaves: u64,
    seed: u64,
    kind: TurbulenceType,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(Turbulence {
    /// The horizontal and vertical frequency of the noise.
    "base_freq" => [base_freq],
    /// The number of octaves of the noise.
    "num_octaves" => [num_octaves],
    /// The seed of the noise.
    "seed" => [seed],
    /// The type of the noise.
    "kind" => [kind],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl Turbulence {
    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feTurbulence")?
            .write(|out| self.region.fmt(out))?
            .attr_if("type", (self.kind,), !self.kind.is_default())?
            .attr_if("seed", (self.seed,), self.seed != 0)?
            .attr_if("baseFrequency", self.base_freq, !self.base_freq.is_zero())?
            .attr_if("numOctaves", (self.num_octaves,), self.num_octaves != 1)?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Turbulence> {
    /// Sets the base frequency of the turbulence noise.
    pub fn base_freq<T>(self, base_freq: T) -> Self
    where
        T: Into<PositiveF32Pair>,
    {
        let base_freq = base_freq.into();
        self.set(|turbulence| turbulence.base_freq = base_freq)
    }

    /// Sets the number of octaves used to generate the noise.
    pub fn num_octaves(self, num_octaves: u64) -> Self {
        self.set(|turbulence| turbulence.num_octaves = num_octaves)
    }

    /// Sets the seed used for noise generation.
    pub fn seed(self, seed: u64) -> Self {
        self.set(|turbulence| turbulence.seed = seed)
    }

    /// Sets the turbulence function type.
    pub fn kind(self, kind: TurbulenceType) -> Self {
        self.set(|turbulence| turbulence.kind = kind)
    }

    /// Configures the turbulence to use fractal noise.
    pub fn fractal_noise(self) -> Self {
        self.set(|turbulence| turbulence.kind = TurbulenceType::FractalNoise)
    }

    /// Sets the color interpolation space used during filtering.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|turbulence| turbulence.color_interpolation = value)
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
        ctx.turbulence().x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feTurbulence x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.turbulence();

        assert_xml(ctx.to_string(), r#"<feTurbulence result="result-1" />"#);
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let kind = TurbulenceType::FractalNoise;
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.turbulence()
            .base_freq((2.5, 3.5))
            .num_octaves(64)
            .seed(92)
            .kind(kind)
            .color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feTurbulence
    baseFrequency="2.5 3.5"
    numOctaves="64"
    seed="92"
    type="{kind}"
    color-interpolation-filters="{color_interpolation}"
    result="result-1"
/>
"#
            ),
        );
    }
}
