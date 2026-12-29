use crate::{
    case::Case,
    filters::{
        filter,
        primitives,
    },
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    [filters(), filter_primitives()]
        .into_iter()
        .flatten()
        .collect()
}

fn filters() -> Vec<Case> {
    cases!(filter {
        FilterUnits::ObjectBoundingBox:
            Filter::blur(4.0).filter_units(FilterUnits::ObjectBoundingBox),
            { "blur": 4, "filter_units": "object_bounding_box" } => { "blur": 4 };
        FilterUnits::UserSpaceOnUse: Filter::blur(4.0).filter_units(FilterUnits::UserSpaceOnUse),
            { "blur": 4, "filter_units": "user_space_on_use" };
        PrimitiveUnits::ObjectBoundingBox:
            Filter::blur(4.0).primitive_units(PrimitiveUnits::ObjectBoundingBox),
            { "blur": 4, "primitive_units": "object_bounding_box" };
        PrimitiveUnits::UserSpaceOnUse:
            Filter::blur(4.0).primitive_units(PrimitiveUnits::UserSpaceOnUse),
            { "blur": 4, "primitive_units": "user_space_on_use" } => { "blur": 4 };
        // default differs from that of gradients
        ColorInterpolation::LinearRgb:
            Filter::new(|_| {}).color_interpolation(ColorInterpolation::LinearRgb),
            { "primitives": [], "color_interpolation": "linear_rgb" } => null;
    })
}

fn filter_primitives() -> Vec<Case> {
    cases!(primitives {
        ChannelSelector::R:
            |ctx| { ctx.displacement_map().x_channel(ChannelSelector::R).finish(); },
            [{ "type": "displacement_map", "x_channel": "r" }];
        ChannelSelector::G:
            |ctx| { ctx.displacement_map().x_channel(ChannelSelector::G).finish(); },
            [{ "type": "displacement_map", "x_channel": "g" }];
        ChannelSelector::B:
            |ctx| { ctx.displacement_map().x_channel(ChannelSelector::B).finish(); },
            [{ "type": "displacement_map", "x_channel": "b" }];
        ChannelSelector::A:
            |ctx| { ctx.displacement_map().x_channel(ChannelSelector::A).finish(); },
            [{ "type": "displacement_map", "x_channel": "a" }] => [{ "type": "displacement_map" }];

        EdgeMode::Duplicate:
            |ctx| { ctx.gaussian_blur().edge_mode(EdgeMode::Duplicate).finish(); },
            [{ "type": "gaussian_blur", "edge_mode": "duplicate" }]
            => [{ "type": "gaussian_blur" }];
        EdgeMode::Wrap: |ctx| { ctx.gaussian_blur().edge_mode(EdgeMode::Wrap).finish(); },
            [{ "type": "gaussian_blur", "edge_mode": "wrap" }];
        EdgeMode::None: |ctx| { ctx.gaussian_blur().edge_mode(EdgeMode::None).finish(); },
            [{ "type": "gaussian_blur", "edge_mode": "none" }];

        MorphologyOperator::Erode:
            |ctx| { ctx.morphology().operator(MorphologyOperator::Erode).finish(); },
            [{ "type": "morphology", "operator": "erode" }] => [{ "type": "morphology" }];
        MorphologyOperator::Dilate:
            |ctx| { ctx.morphology().operator(MorphologyOperator::Dilate).finish(); },
            [{ "type": "morphology", "operator": "dilate" }];

        TurbulenceType::Turbulence:
            |ctx| { ctx.turbulence().kind(TurbulenceType::Turbulence).finish(); },
            [{ "type": "turbulence", "kind": "turbulence" }] => [{ "type": "turbulence" }];
        TurbulenceType::FractalNoise:
            |ctx| { ctx.turbulence().kind(TurbulenceType::FractalNoise).finish(); },
            [{ "type": "turbulence", "kind": "fractal_noise" }];
    })
}
