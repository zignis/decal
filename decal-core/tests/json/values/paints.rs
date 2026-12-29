use crate::{
    case::Case,
    paints::paint,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(paint {
        GradientUnits::ObjectBoundingBox:
            LinearGradient::new().units(GradientUnits::ObjectBoundingBox),
            { "type": "linear_gradient", "units": "object_bounding_box" }
            => { "type": "linear_gradient" };
        GradientUnits::UserSpaceOnUse: LinearGradient::new().units(GradientUnits::UserSpaceOnUse),
            { "type": "linear_gradient", "units": "user_space_on_use" };

        SpreadMethod::Pad: LinearGradient::new().spread_method(SpreadMethod::Pad),
            { "type": "linear_gradient", "spread_method": "pad" } => { "type": "linear_gradient" };
        SpreadMethod::Reflect: LinearGradient::new().spread_method(SpreadMethod::Reflect),
            { "type": "linear_gradient", "spread_method": "reflect" };
        SpreadMethod::Repeat: LinearGradient::new().spread_method(SpreadMethod::Repeat),
            { "type": "linear_gradient", "spread_method": "repeat" };

        ColorInterpolation::SRgb:
            LinearGradient::new().color_interpolation(ColorInterpolation::SRgb),
            { "type": "linear_gradient", "color_interpolation": "srgb" }
            => { "type": "linear_gradient" };
        ColorInterpolation::LinearRgb:
            LinearGradient::new().color_interpolation(ColorInterpolation::LinearRgb),
            { "type": "linear_gradient", "color_interpolation": "linear_rgb" };

        PatternUnits::ObjectBoundingBox:
            Pattern::new(String::new()).pattern_units(PatternUnits::ObjectBoundingBox),
            { "type": "pattern", "content": "", "pattern_units": "object_bounding_box" }
            => { "type": "pattern", "content": "" };
        PatternUnits::UserSpaceOnUse:
            Pattern::new(String::new()).pattern_units(PatternUnits::UserSpaceOnUse),
            { "type": "pattern", "content": "", "pattern_units": "user_space_on_use" };
        PatternContentUnits::ObjectBoundingBox:
            Pattern::new(String::new())
                .pattern_content_units(PatternContentUnits::ObjectBoundingBox),
            { "type": "pattern", "content": "", "pattern_content_units": "object_bounding_box" };
        PatternContentUnits::UserSpaceOnUse:
            Pattern::new(String::new()).pattern_content_units(PatternContentUnits::UserSpaceOnUse),
            { "type": "pattern", "content": "", "pattern_content_units": "user_space_on_use" }
            => { "type": "pattern", "content": "" };
    })
}
