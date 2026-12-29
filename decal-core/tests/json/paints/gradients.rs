use crate::{
    case::Case,
    paints::paint,
};
use decal::prelude::*;

/// A stop of a gradient.
mod stop {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(stop: impl Into<Stop>) -> Scene {
        super::paint::scene(LinearGradient::new().stop(stop))
    }

    pub fn json(json: Value) -> Value {
        super::paint::json(json!({ "type": "linear_gradient", "stops": [json] }))
    }
}

pub fn cases() -> Vec<Case> {
    [linear_gradients(), radial_gradients(), stops()]
        .into_iter()
        .flatten()
        .collect()
}

fn linear_gradients() -> Vec<Case> {
    cases!(paint {
        LinearGradient::new: LinearGradient::new(), { "type": "linear_gradient" };
        LinearGradient::angle: LinearGradient::angle(90.0),
            { "type": "linear_gradient", "angle": 90 }
            => { "type": "linear_gradient", "x1": "0%", "y1": "50%", "y2": "50%" };
        LinearGradient::top: LinearGradient::top(),
            { "type": "linear_gradient", "angle": "top" }
            => { "type": "linear_gradient", "y1": "100%", "x2": 0 };
        LinearGradient::right: LinearGradient::right(),
            { "type": "linear_gradient", "angle": "right" } => { "type": "linear_gradient" };
        LinearGradient::bottom: LinearGradient::bottom(),
            { "type": "linear_gradient", "angle": "bottom" }
            => { "type": "linear_gradient", "x2": 0, "y2": "100%" };
        LinearGradient::left: LinearGradient::left(),
            { "type": "linear_gradient", "angle": "left" }
            => { "type": "linear_gradient", "x1": "100%", "x2": 0 };
        LinearGradient::top_left: LinearGradient::top_left(),
            { "type": "linear_gradient", "angle": "top_left" }
            => { "type": "linear_gradient", "x1": "100%", "y1": "100%", "x2": 0 };
        LinearGradient::top_right: LinearGradient::top_right(),
            { "type": "linear_gradient", "angle": "top_right" }
            => { "type": "linear_gradient", "y1": "100%" };
        LinearGradient::bottom_left: LinearGradient::bottom_left(),
            { "type": "linear_gradient", "angle": "bottom_left" }
            => { "type": "linear_gradient", "x1": "100%", "x2": 0, "y2": "100%" };
        LinearGradient::bottom_right: LinearGradient::bottom_right(),
            { "type": "linear_gradient", "angle": "bottom_right" }
            => { "type": "linear_gradient", "y2": "100%" };
        LinearGradient::stop: LinearGradient::new().stop((0.5, rgb(0xff0000))),
            { "type": "linear_gradient", "stops": [{ "offset": 0.5, "color": "#ff0000" }] };
        LinearGradient::stops:
            LinearGradient::new().stops([(0.0, rgb(0xff0000)), (1.0, rgb(0x0000ff))]),
            { "type": "linear_gradient", "stops": [[0, "red"], [1, "blue"]] }
            => {
                "type": "linear_gradient",
                "stops": [{ "color": "#ff0000" }, { "offset": 1, "color": "#0000ff" }],
            };
        LinearGradient::units: LinearGradient::new().units(GradientUnits::UserSpaceOnUse),
            { "type": "linear_gradient", "units": "user_space_on_use" };
        LinearGradient::x1: LinearGradient::new().x1(4), { "type": "linear_gradient", "x1": 4 };
        LinearGradient::y1: LinearGradient::new().y1(4), { "type": "linear_gradient", "y1": 4 };
        LinearGradient::x2: LinearGradient::new().x2(4), { "type": "linear_gradient", "x2": 4 };
        LinearGradient::y2: LinearGradient::new().y2(4), { "type": "linear_gradient", "y2": 4 };
        LinearGradient::spread_method:
            LinearGradient::new().spread_method(SpreadMethod::Reflect),
            { "type": "linear_gradient", "spread_method": "reflect" };
        LinearGradient::transform:
            LinearGradient::new().transform(GradientTransform::new().scale(2.0)),
            { "type": "linear_gradient", "transform": { "scale": 2 } }
            => { "type": "linear_gradient", "transform": { "matrix": [2, 0, 0, 2, 0, 0] } };
        LinearGradient::color_interpolation:
            LinearGradient::new().color_interpolation(ColorInterpolation::LinearRgb),
            { "type": "linear_gradient", "color_interpolation": "linear_rgb" };
    })
}

fn radial_gradients() -> Vec<Case> {
    cases!(paint {
        RadialGradient::new: RadialGradient::new(), { "type": "radial_gradient" };
        RadialGradient::r: RadialGradient::new().r(4), { "type": "radial_gradient", "r": 4 };
        RadialGradient::cx: RadialGradient::new().cx(4), { "type": "radial_gradient", "cx": 4 };
        RadialGradient::cy: RadialGradient::new().cy(4), { "type": "radial_gradient", "cy": 4 };
        RadialGradient::fx: RadialGradient::new().fx(4), { "type": "radial_gradient", "fx": 4 };
        RadialGradient::fy: RadialGradient::new().fy(4), { "type": "radial_gradient", "fy": 4 };
        RadialGradient::fr: RadialGradient::new().fr(4), { "type": "radial_gradient", "fr": 4 };
        RadialGradient::stop: RadialGradient::new().stop((0.5, rgb(0xff0000))),
            { "type": "radial_gradient", "stops": [{ "offset": 0.5, "color": "#ff0000" }] };
        RadialGradient::stops:
            RadialGradient::new().stops([(0.0, rgb(0xff0000)), (1.0, rgb(0x0000ff))]),
            {
                "type": "radial_gradient",
                "stops": [{ "color": "#ff0000" }, { "offset": 1, "color": "#0000ff" }],
            };
        RadialGradient::units: RadialGradient::new().units(GradientUnits::UserSpaceOnUse),
            { "type": "radial_gradient", "units": "user_space_on_use" };
        RadialGradient::spread_method: RadialGradient::new().spread_method(SpreadMethod::Repeat),
            { "type": "radial_gradient", "spread_method": "repeat" };
        RadialGradient::transform:
            RadialGradient::new().transform(GradientTransform::new().translate((3.0, 4.0))),
            { "type": "radial_gradient", "transform": { "matrix": [1, 0, 0, 1, 3, 4] } };
        RadialGradient::color_interpolation:
            RadialGradient::new().color_interpolation(ColorInterpolation::LinearRgb),
            { "type": "radial_gradient", "color_interpolation": "linear_rgb" };
    })
}

fn stops() -> Vec<Case> {
    cases!(stop {
        Stop::new: Stop::new(), {};
        Stop::offset: Stop::new().offset(0.5), { "offset": 0.5 };
        Stop::offset_pct: Stop::new().offset_pct(25.0), { "offset_pct": 25 } => { "offset": 0.25 };
        Stop::color: Stop::new().color(rgb(0xff0000)), { "color": "#ff0000" };
        Stop::opacity: Stop::new().opacity(0.5), { "opacity": 0.5 };
        Stop::from: Stop::from((0.5, rgb(0xff0000))), [0.5, "red"]
            => { "offset": 0.5, "color": "#ff0000" };
        Stop::from: Stop::from((rgb(0xff0000), 0.5)), ["red", 0.5]
            => { "color": "#ff0000", "opacity": 0.5 };
        Stop::from: Stop::from((0.25, rgb(0xff0000), 0.5)), [0.25, "red", 0.5]
            => { "offset": 0.25, "color": "#ff0000", "opacity": 0.5 };
    })
}
