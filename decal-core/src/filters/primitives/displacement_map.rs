use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::{
        ff32,
        properties,
    },
    primitives::{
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
use strict_num::FiniteF32;

/// The color channel, used when sampling values from the [`DisplacementMap`]
/// filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum ChannelSelector {
    /// Use the red channel.
    R,
    /// Use the green channel.
    G,
    /// Use the blue channel.
    B,
    /// Use the alpha channel.
    #[default]
    A,
}

impl IsDefault for ChannelSelector {}

/// The displacement map filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct DisplacementMap {
    pub(crate) input: Option<FilterInput>,
    pub(crate) map: Option<FilterInput>,
    scale: FiniteF32,
    x_channel_selector: ChannelSelector,
    y_channel_selector: ChannelSelector,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(DisplacementMap {
    /// How far the pixels are moved.
    "scale" => [scale] as Number,
    /// The channel of the map that moves pixels horizontally.
    "x_channel" => [x_channel_selector],
    /// The channel of the map that moves pixels vertically.
    "y_channel" => [y_channel_selector],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl DisplacementMap {
    /// Creates a new [`DisplacementMap`] primitive.
    pub(crate) fn new(input: Option<FilterInput>, map: Option<FilterInput>) -> Self {
        DisplacementMap {
            input,
            map,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feDisplacementMap")?
            .write(|out| self.region.fmt(out))?
            .attrs([
                ("in", self.input.map(|x| (x,))),
                ("in2", self.map.map(|x| (x,))),
            ])?
            .attr_if("scale", self.scale, self.scale.get() != 0.0)?
            .attr_if(
                "xChannelSelector",
                (self.x_channel_selector,),
                !self.x_channel_selector.is_default(),
            )?
            .attr_if(
                "yChannelSelector",
                (self.y_channel_selector,),
                !self.y_channel_selector.is_default(),
            )?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, DisplacementMap> {
    /// Sets the displacement scale factor.
    pub fn scale(self, scale: f32) -> Self {
        self.set(|displacement| displacement.scale = ff32!(scale))
    }

    /// Sets the channel used for horizontal displacement.
    pub fn x_channel(self, channel_selector: ChannelSelector) -> Self {
        self.set(|displacement| displacement.x_channel_selector = channel_selector)
    }

    /// Sets the channel used for vertical displacement.
    pub fn y_channel(self, channel_selector: ChannelSelector) -> Self {
        self.set(|displacement| displacement.y_channel_selector = channel_selector)
    }

    /// Sets the color interpolation space used during displacement.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|displacement| displacement.color_interpolation = value)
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
        ctx.displacement_map(None, None)
            .x(0.5)
            .y(0.6)
            .width(110)
            .height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feDisplacementMap x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.displacement_map(None, None);

        assert_xml(
            ctx.to_string(),
            r#"<feDisplacementMap result="result-1" />"#,
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        let map = ctx.source_alpha();
        let x_channel = ChannelSelector::R;
        let y_channel = ChannelSelector::B;
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.displacement_map(input, map)
            .scale(2.5)
            .x_channel(x_channel)
            .y_channel(y_channel)
            .color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feDisplacementMap
    in="{input}"
    in2="{map}"
    scale="2.5"
    xChannelSelector="{x_channel}"
    yChannelSelector="{y_channel}"
    color-interpolation-filters="{color_interpolation}"
    result="result-1"
/>
"#
            ),
        );
    }
}
