use crate::case::{
    Case,
    check,
};
use decal::{
    filters::filter_primitives::Order,
    prelude::*,
};

mod custom;
mod lights;

/// The filter of a node.
pub mod filter {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(filter: impl Into<Filter>) -> Scene {
        Scene::new(Block::new().fx(filter).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "block", "fx": json })
    }
}

/// The primitives of a custom filter.
pub mod primitives {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(build: impl FnOnce(&mut FilterContext)) -> Scene {
        super::filter::scene(Filter::new(build))
    }

    pub fn json(json: Value) -> Value {
        super::filter::json(json!({ "primitives": json }))
    }
}

/// A function for the red channel.
pub mod function {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(function: TransferFunction) -> Scene {
        super::primitives::scene(|ctx| {
            ctx.component_transfer().func_r(function).finish();
        })
    }

    pub fn json(json: Value) -> Value {
        super::primitives::json(json!([{ "type": "component_transfer", "func_r": json }]))
    }
}

/// The operator of a composite primitive.
pub mod operator {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(operator: CompositeOperator) -> Scene {
        super::primitives::scene(|ctx| {
            ctx.composite().operator(operator).finish();
        })
    }

    pub fn json(json: Value) -> Value {
        super::primitives::json(json!([{ "type": "composite", "operator": json }]))
    }
}

/// The light of a lighting primitive.
pub mod light {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(light: LightSource) -> Scene {
        super::primitives::scene(|ctx| {
            ctx.diffuse_lighting(light).finish();
        })
    }

    pub fn json(json: Value) -> Value {
        super::primitives::json(json!([{ "type": "diffuse_lighting", "light_source": json }]))
    }
}

/// The input of a primitive.
pub mod input {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(input: FilterInput) -> Scene {
        super::primitives::scene(|ctx| {
            ctx.offset().input(input).finish();
        })
    }

    pub fn json(json: Value) -> Value {
        super::primitives::json(json!([{ "type": "offset", "input": json }]))
    }
}

pub fn cases() -> Vec<Case> {
    [filters(), custom::cases(), lights::cases(), arguments()]
        .into_iter()
        .flatten()
        .collect()
}

fn filters() -> Vec<Case> {
    cases!(filter {
        Filter::blur: Filter::blur(4.0), { "blur": 4 };
        Filter::brightness: Filter::brightness(1.5), { "brightness": 1.5 };
        Filter::contrast: Filter::contrast(1.5), { "contrast": 1.5 };
        Filter::drop_shadow: Filter::drop_shadow(1.0, 2.0, 3.0, rgb(0xff0000)),
            { "drop_shadow": { "dx": 1, "dy": 2, "blur_amount": 3, "color": "#ff0000" } };
        Filter::drop_shadow: Filter::drop_shadow(0.0, 4.0, 0.0, None),
            { "drop_shadow": { "dy": 4 } };
        Filter::grayscale: Filter::grayscale(0.5), { "grayscale": 0.5 };
        Filter::hue_rotate: Filter::hue_rotate(90.0), { "hue_rotate": 90 };
        Filter::invert: Filter::invert(0.5), { "invert": 0.5 };
        Filter::opacity: Filter::opacity(0.5), { "opacity": 0.5 };
        Filter::posterize: Filter::posterize(4), { "posterize": 4 };
        Filter::saturate: Filter::saturate(2.0), { "saturate": 2 };
        Filter::sepia: Filter::sepia(0.5), { "sepia": 0.5 };
        Filter::from: Filter::from([Filter::blur(1.0), Filter::blur(1.0), Filter::posterize(3)]),
            [{ "blur": 1 }, { "blur": 1 }, { "posterize": 3 }];
        Filter::from: Filter::from(vec![Filter::blur(1.0)]), [{ "blur": 1 }] => { "blur": 1 };
        Filter::new: Filter::new(|_| {}), { "primitives": [] } => null;
        // chains with a custom filter are custom filters
        Filter::from:
            Filter::from([
                Filter::new(|ctx| { ctx.offset().dx(1.0).finish(); }),
                Filter::new(|ctx| { ctx.offset().dy(2.0).finish(); }),
            ]),
            [
                { "primitives": [{ "type": "offset", "dx": 1 }] },
                { "primitives": [{ "type": "offset", "dy": 2 }] },
            ]
            => { "primitives": [{ "type": "offset", "dx": 1 }, { "type": "offset", "dy": 2 }] };

        Filter::filter_units: Filter::new(|_| {}).filter_units(FilterUnits::UserSpaceOnUse),
            { "primitives": [], "filter_units": "user_space_on_use" };
        Filter::primitive_units:
            Filter::new(|_| {}).primitive_units(PrimitiveUnits::ObjectBoundingBox),
            { "primitives": [], "primitive_units": "object_bounding_box" };
        Filter::color_interpolation:
            Filter::new(|_| {}).color_interpolation(ColorInterpolation::SRgb),
            { "primitives": [], "color_interpolation": "srgb" };
        FilterRegionConfig::x: Filter::blur(4.0).x(pct(-20)), { "blur": 4, "x": "-20%" };
        FilterRegionConfig::y: Filter::blur(4.0).y(pct(-20)), { "blur": 4, "y": "-20%" };
        FilterRegionConfig::width: Filter::blur(4.0).width(pct(140)),
            { "blur": 4, "width": "140%" };
        FilterRegionConfig::height: Filter::blur(4.0).height(100), { "blur": 4, "height": 100 };
        // last filter of a chain has the region
        FilterRegionConfig::x: [Filter::blur(4.0), Filter::sepia(1.0).x(1)],
            [{ "blur": 4 }, { "sepia": 1, "x": 1 }];
    })
}

fn arguments() -> Vec<Case> {
    let functions = cases!(function {
        TransferFunction::identity: TransferFunction::identity(), "identity" => null;
        TransferFunction::table: TransferFunction::table(vec![0.0, 0.5, 1.0]),
            { "table": [0, 0.5, 1] };
        TransferFunction::discrete: TransferFunction::discrete(vec![0.0, 1.0]),
            { "discrete": [0, 1] };
        TransferFunction::linear: TransferFunction::linear(2.0, 0.5),
            { "linear": { "slope": 2, "intercept": 0.5 } };
        TransferFunction::gamma: TransferFunction::gamma(1.0, 2.0, 0.5),
            { "gamma": { "amplitude": 1, "exponent": 2, "offset": 0.5 } };
    });

    let operators = cases!(operator {
        CompositeOperator::over: CompositeOperator::over(), "over" => null;
        CompositeOperator::r#in: CompositeOperator::r#in(), "in";
        CompositeOperator::out: CompositeOperator::out(), "out";
        CompositeOperator::atop: CompositeOperator::atop(), "atop";
        CompositeOperator::xor: CompositeOperator::xor(), "xor";
        CompositeOperator::lighter: CompositeOperator::lighter(), "lighter";
        CompositeOperator::arithmetic: CompositeOperator::arithmetic(0.1, 0.2, 0.3, 0.4),
            { "arithmetic": { "k1": 0.1, "k2": 0.2, "k3": 0.3, "k4": 0.4 } };
    });

    let lights = cases!(light {
        LightSource::distant_light: LightSource::distant_light(45.0, 60.0),
            { "distant_light": { "azimuth": 45, "elevation": 60 } };
        LightSource::point_light: LightSource::point_light(1.0, 2.0, 3.0),
            { "point_light": { "x": 1, "y": 2, "z": 3 } };
        LightSource::spot_light:
            LightSource::spot_light((1.0, 2.0, 3.0), (4.0, 5.0, 6.0), None, None),
            { "spot_light": { "location": [1, 2, 3], "points_at": [4, 5, 6] } };
        LightSource::spot_light:
            LightSource::spot_light((1.0, 2.0, 3.0), (4.0, 5.0, 6.0), Some(7.0), Some(8.0)),
            {
                "spot_light": {
                    "location": [1, 2, 3],
                    "points_at": [4, 5, 6],
                    "specular_exponent": 7,
                    "limiting_cone_angle": 8,
                },
            };
    });

    let results = cases!(primitives {
        FilterInput::from:
            |ctx| {
                let flood = ctx.flood().finish();
                ctx.offset().input(FilterInput::from(flood)).finish();
            },
            [{ "type": "flood", "result": "a" }, { "type": "offset", "input": "a" }]
            => [{ "type": "flood", "result": "result_1" }, { "type": "offset", "input": "result_1" }];
        Order::from:
            |ctx| { ctx.convolve_matrix(vec![]).order(Order::from((2, 1))).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "order": [2, 1] }];
        Order::from: |ctx| { ctx.convolve_matrix(vec![]).order(Order::from(2)).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "order": 2 }];
        PositiveF32Pair::from:
            |ctx| { ctx.morphology().radius(PositiveF32Pair::from((2.0, 0.0))).finish(); },
            [{ "type": "morphology", "radius": [2, 0] }];
        PositiveF32Pair::from:
            |ctx| { ctx.morphology().radius(PositiveF32Pair::from(2.0)).finish(); },
            [{ "type": "morphology", "radius": 2 }];
    });

    let inputs = cases!(input {
        FilterInput::source_graphic: FilterInput::source_graphic(), "source_graphic";
        FilterInput::source_alpha: FilterInput::source_alpha(), "source_alpha";
    });

    [functions, operators, lights, results, inputs]
        .into_iter()
        .flatten()
        .collect()
}

#[test]
fn filters_match_json_output() {
    check(cases());
}
