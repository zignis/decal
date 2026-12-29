use super::object::{
    Object,
    Sample,
};
use serde_json::{
    Value,
    json,
};

/// The error of a filter without an effect.
pub const NO_EFFECT: &str = "expected a preset like `blur` or `primitives`";

pub fn objects() -> Vec<Object> {
    let light = json!({ "point_light": { "x": 1, "y": 2, "z": 3 } });

    vec![
        effect(),
        filter(),
        shadow(),
        primitive(
            &["Flood", "FilterRegion"],
            json!({ "type": "flood" }),
            samples! {
                "color": "#ff0000", default null, not "reddish":
                    r#"expected a CSS color, found "reddish""#;
                "opacity": 0.5, default 1, not 2: "expected a number from 0 to 1, found 2";
                "x": 10, default null, not "auto":
                    r#"expected a number or a percentage like "50%", found "auto""#;
                "y": 10, default null, not true:
                    r#"invalid type: boolean `true`, expected a number or a percentage like "50%""#;
                "width": 10, default null, not []:
                    r#"invalid type: sequence, expected a number or a percentage like "50%""#;
                "height": "50%", default null, not {}:
                    r#"invalid type: map, expected a number or a percentage like "50%""#;
            },
        ),
        primitive(
            &["Image"],
            json!({ "type": "image", "href": "a.png" }),
            samples! {
                "href": "b.png", default "", not 1: "invalid type: integer `1`, expected a string";
                "cross_origin": "anonymous", default null, not true:
                    "invalid type: boolean `true`, expected one of `anonymous`, `use_credentials`";
                "preserve_aspect_ratio": "align_none", default "meet", not 1:
                    r#"expected an alignment like "x_min_y_min", "meet" or "slice", or a list with both, found 1"#;
            },
        ),
        primitive(
            &["GaussianBlur"],
            json!({ "type": "gaussian_blur" }),
            samples! {
                "std_deviation": [4, 0], default 0, not "4":
                    r#"expected a number of at least 0, found "4""#;
                "edge_mode": "wrap", default "duplicate", not "clamp":
                    "unknown variant `clamp`, expected one of `duplicate`, `wrap`, `none`";
                "color_interpolation": "srgb", default "linear_rgb", not true:
                    "invalid type: boolean `true`, expected one of `srgb`, `linear_rgb`";
            },
        ),
        primitive(
            &["Turbulence"],
            json!({ "type": "turbulence" }),
            samples! {
                "base_freq": [0.05, 0.1], default 0, not [1, 2, 3]: "expected 1 to 2 values, found 3";
                "num_octaves": 3, default 1, not 1.5:
                    "expected a whole number of at least 0, found 1.5";
                "seed": 7, default 0, not (-1): "expected a whole number of at least 0, found -1";
                "kind": "fractal_noise", default "turbulence", not "noise":
                    "unknown variant `noise`, expected `turbulence` or `fractal_noise`";
                "color_interpolation": "srgb", default "linear_rgb", not 1:
                    "invalid type: integer `1`, expected one of `srgb`, `linear_rgb`";
            },
        ),
        primitive(
            &["ColorMatrix"],
            json!({ "type": "color_matrix" }),
            samples! {
                "matrix": "luminance_to_alpha", default "identity", not [[1]]:
                    "[0]: expected 5 values, found 1";
                "saturate": 0.5, default null, not "1":
                    r#"expected a number of at least 0, found "1""#;
                "hue_rotate": 90, default null, not true:
                    "invalid type: boolean `true`, expected a number";
                "color_interpolation": "srgb", default "linear_rgb", not []:
                    "invalid type: sequence, expected one of `srgb`, `linear_rgb`";
            },
        ),
        primitive(
            &["ComponentTransfer"],
            json!({ "type": "component_transfer" }),
            samples! {
                "func_r": { "linear": { "slope": 2, "intercept": 0 } }, default null, not "linear":
                    "`linear` needs a value";
                "func_g": { "discrete": [0, 1] }, default null, not 1:
                    "invalid type: integer `1`, expected one of `identity`, `table`, `discrete`, `linear`, `gamma`";
                "func_b": { "table": [0, 1] }, default null, not { "table": 1 }:
                    ".table: invalid type: integer `1`, expected a sequence";
                "func_a": { "linear": { "slope": 1, "intercept": 1 } }, default null, not { "cubic": 1 }:
                    "unknown variant `cubic`, expected one of `identity`, `table`, `discrete`, `linear`, `gamma`";
                "color_interpolation": "srgb", default "linear_rgb", not {}:
                    "invalid type: map, expected one of `srgb`, `linear_rgb`";
            },
        ),
        primitive(
            &["DisplacementMap"],
            json!({ "type": "displacement_map" }),
            samples! {
                "scale": 20, default 0, not "20": r#"expected a number, found "20""#;
                "x_channel": "r", default "a", not "x":
                    "unknown variant `x`, expected one of `r`, `g`, `b`, `a`";
                "y_channel": "g", default "a", not "G":
                    "unknown variant `G`, expected one of `r`, `g`, `b`, `a`";
                "color_interpolation": "srgb", default "linear_rgb", not "":
                    "unknown variant ``, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["Composite"],
            json!({ "type": "composite" }),
            samples! {
                "operator": "xor", default "over", not "and":
                    "unknown variant `and`, expected one of `over`, `in`, `out`, `atop`, `xor`, `lighter`, `arithmetic`";
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["Blend"],
            json!({ "type": "blend" }),
            samples! {
                "mode": "screen", default "normal", not "add":
                    "unknown variant `add`, expected one of `normal`, `darken`, `multiply`, `color_burn`, `lighten`, `screen`, `color_dodge`, `overlay`, `soft_light`, `hard_light`, `difference`, `exclusion`, `hue`, `saturation`, `color`, `luminosity`";
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["Merge"],
            json!({ "type": "merge", "inputs": [] }),
            samples! {
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["SpecularLighting"],
            json!({ "type": "specular_lighting", "light_source": light }),
            samples! {
                "light_source": { "distant_light": { "azimuth": 1, "elevation": 2 } }, default null, not "sun":
                    "unknown variant `sun`, expected one of `distant_light`, `point_light`, `spot_light`";
                "lighting_color": "#ff0000", default null, not 1: "expected a CSS color, found 1";
                "surface_scale": 2, default 1, not "1": r#"expected a number, found "1""#;
                "specular_constant": 2, default 1, not "1":
                    r#"expected a number of at least 0, found "1""#;
                "specular_exponent": 2, default 1, not "1":
                    r#"expected a number of at least 0, found "1""#;
                "kernel_unit_length": [1, 2], default null, not [1, 2, 3]:
                    "expected 1 to 2 values, found 3";
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["DiffuseLighting"],
            json!({ "type": "diffuse_lighting", "light_source": light }),
            samples! {
                "light_source": { "distant_light": { "azimuth": 1, "elevation": 2 } }, default null, not { "sun": 1 }:
                    "unknown variant `sun`, expected one of `distant_light`, `point_light`, `spot_light`";
                "lighting_color": "#ff0000", default null, not "reddish":
                    r#"expected a CSS color, found "reddish""#;
                "surface_scale": 2, default 1, not "1": r#"expected a number, found "1""#;
                "diffuse_constant": 2, default 1, not "1":
                    r#"expected a number of at least 0, found "1""#;
                "kernel_unit_length": [1, 2], default null, not "a":
                    r#"expected a number of at least 0, found "a""#;
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["ConvolveMatrix"],
            json!({ "type": "convolve_matrix", "kernel_matrix": [1, 2] }),
            samples! {
                "order": [2, 1], default 3, not 1.5:
                    "expected a whole number from 0 to 4294967295, found 1.5";
                "kernel_matrix": [1, 0, 0.5, 1], default [], not "1 0":
                    r#"invalid type: string "1 0", expected a sequence"#;
                "divisor": 2, default null, not "2": r#"expected a number, found "2""#;
                "bias": 0.5, default 0, not "0": r#"expected a number, found "0""#;
                "target_x": 1, default null, not (-1):
                    "expected a whole number from 0 to 4294967295, found -1";
                "target_y": 1, default null, not 1.5:
                    "expected a whole number from 0 to 4294967295, found 1.5";
                "edge_mode": "wrap", default "duplicate", not "clamp":
                    "unknown variant `clamp`, expected one of `duplicate`, `wrap`, `none`";
                "preserve_alpha": true, default false, not 1:
                    "invalid type: integer `1`, expected a boolean";
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["DropShadow"],
            json!({ "type": "drop_shadow" }),
            samples! {
                "dx": 4, default 2, not "4": r#"expected a number, found "4""#;
                "dy": 4, default 2, not true: "invalid type: boolean `true`, expected a number";
                "std_deviation": 4, default 2, not "4":
                    r#"expected a number of at least 0, found "4""#;
                "flood_color": "#ff0000", default null, not "reddish":
                    r#"expected a CSS color, found "reddish""#;
                "flood_opacity": 0.5, default null, not 1.5:
                    "expected a number from 0 to 1, found 1.5";
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["Morphology"],
            json!({ "type": "morphology" }),
            samples! {
                "operator": "dilate", default "erode", not "grow":
                    "unknown variant `grow`, expected `erode` or `dilate`";
                "radius": [1, 2], default 0, not "1": r#"expected a number of at least 0, found "1""#;
                "color_interpolation": "srgb", default "linear_rgb", not "lab":
                    "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            },
        ),
        primitive(
            &["Offset"],
            json!({ "type": "offset" }),
            samples! {
                "dx": 4, default 0, not "4": r#"expected a number, found "4""#;
                "dy": 4, default 0, not []: "invalid type: sequence, expected a number";
            },
        ),
        primitive(
            &["Tile", "FilterRegion"],
            json!({ "type": "tile" }),
            samples! {
                "x": 10, default null, not "a":
                    r#"expected a number or a percentage like "50%", found "a""#;
            },
        ),
    ]
}

/// The only primitive of a filter.
fn primitive(types: &'static [&'static str], base: Value, samples: Vec<Sample>) -> Object {
    let name = base["type"].to_string().replace('"', "").leak();

    Object {
        types,
        names: [name, name],
        scene: r#"{"type":"row","fx":{"primitives":[$]}}"#,
        path: "fx.primitives[0]",
        is_base_valid: true,
        short_key: None,
        base,
        samples,
    }
}

/// The filter of a node.
fn fx(types: &'static [&'static str], base: Value, samples: Vec<Sample>) -> Object {
    Object {
        types,
        names: ["filter", "filter"],
        scene: r#"{"type":"row","fx":$}"#,
        path: "fx",
        is_base_valid: true,
        short_key: None,
        base,
        samples,
    }
}

fn effect() -> Object {
    Object {
        is_base_valid: false,
        ..fx(
            &["Effect"],
            json!({}),
            samples! {
                "primitives": [{ "type": "tile" }], default null, not "tile":
                    r#"invalid type: string "tile", expected a list of filter primitives"#;
                "blur": 4, default null, not "4": r#"expected a number, found "4""#;
                "brightness": 2, default null, not "4": r#"expected a number, found "4""#;
                "contrast": 2, default null, not true:
                    "invalid type: boolean `true`, expected a number";
                "drop_shadow": { "dx": 1, "dy": 2, "blur_amount": 3 }, default null, not 4:
                    "expected a drop_shadow object, found 4";
                "grayscale": 0.5, default null, not "4": r#"expected a number, found "4""#;
                "hue_rotate": 90, default null, not "90deg": r#"expected a number, found "90deg""#;
                "invert": 0.5, default null, not []: "invalid type: sequence, expected a number";
                "opacity": 0.5, default null, not "4": r#"expected a number, found "4""#;
                "posterize": 4, default null, not 256:
                    "expected a whole number from 0 to 255, found 256";
                "saturate": 2, default null, not {}: "invalid type: map, expected a number";
                "sepia": 0.5, default null, not "4": r#"expected a number, found "4""#;
            },
        )
    }
}

fn filter() -> Object {
    fx(
        &["Filter", "FilterRegion"],
        json!({ "primitives": [{ "type": "tile" }] }),
        samples! {
            "filter_units": "user_space_on_use", default "object_bounding_box", not "user":
                "unknown variant `user`, expected `object_bounding_box` or `user_space_on_use`";
            "primitive_units": "object_bounding_box", default "user_space_on_use", not 1:
                "invalid type: integer `1`, expected one of `object_bounding_box`, `user_space_on_use`";
            "color_interpolation": "srgb", default "linear_rgb", not "lab":
                "unknown variant `lab`, expected `srgb` or `linear_rgb`";
            "x": 10, default null, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "y": 10, default null, not true:
                r#"invalid type: boolean `true`, expected a number or a percentage like "50%""#;
            "width": 10, default null, not []:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "height": "50%", default null, not {}:
                r#"invalid type: map, expected a number or a percentage like "50%""#;
        },
    )
}

fn shadow() -> Object {
    Object {
        types: &["Shadow"],
        names: ["drop_shadow", "drop_shadow"],
        scene: r#"{"type":"row","fx":{"drop_shadow":$}}"#,
        path: "fx.drop_shadow",
        base: json!({}),
        is_base_valid: true,
        short_key: None,
        samples: samples! {
            "dx": 4, default 0, not "4": r#"expected a number, found "4""#;
            "dy": 4, default 0, not true: "invalid type: boolean `true`, expected a number";
            "blur_amount": 4, default 0, not []: "invalid type: sequence, expected a number";
            "color": "#ff0000", default null, not "reddish":
                r#"expected a CSS color, found "reddish""#;
        },
    }
}
