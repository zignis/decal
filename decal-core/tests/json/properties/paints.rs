use super::object::{
    Object,
    Sample,
};
use serde_json::{
    Value,
    json,
};

pub fn objects() -> Vec<Object> {
    vec![
        linear_gradient(),
        radial_gradient(),
        stop(),
        pattern(),
        image(),
        layer(),
    ]
}

fn background(
    types: &'static [&'static str],
    name: &'static str,
    base: Value,
    samples: Vec<Sample>,
) -> Object {
    Object {
        types,
        names: [name, name],
        scene: r#"{"type":"row","background":$}"#,
        path: "background",
        is_base_valid: true,
        short_key: None,
        base,
        samples,
    }
}

fn linear_gradient() -> Object {
    background(
        &["LinearGradient"],
        "linear_gradient",
        json!({ "type": "linear_gradient" }),
        samples! {
            "x1": 10, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "y1": "25%", default 0, not true:
                r#"invalid type: boolean `true`, expected a number or a percentage like "50%""#;
            "x2": 10, default "100%", not []:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "y2": 10, default 0, not {}:
                r#"invalid type: map, expected a number or a percentage like "50%""#;
            "stops": [{ "color": "#ff0000" }], default [], not 1:
                "invalid type: integer `1`, expected a sequence";
            "units": "user_space_on_use", default "object_bounding_box", not "userSpaceOnUse":
                "unknown variant `userSpaceOnUse`, expected `object_bounding_box` or `user_space_on_use`";
            "spread_method": "reflect", default "pad", not "mirror":
                "unknown variant `mirror`, expected one of `pad`, `reflect`, `repeat`";
            "transform": { "matrix": [1, 0, 0, 1, 2, 3] }, default [], not { "rotate_x": 45 }:
                "unknown variant `rotate_x`, expected one of `matrix`, `translate`, `translate_x`, `translate_y`, `scale`, `scale_x`, `scale_y`, `rotate`, `rotate_at`, `skew`, `skew_x`, `skew_y`";
            "color_interpolation": "linear_rgb", default "srgb", not "sRGB":
                "unknown variant `sRGB`, expected `srgb` or `linear_rgb`";
            "angle": "bottom" => { "x2": 0, "y2": "100%" }, default "right", not "down":
                r#"expected an angle in degrees or a side like "top" / "bottom_right", found "down""#;
        },
    )
}

fn radial_gradient() -> Object {
    background(
        &["RadialGradient"],
        "radial_gradient",
        json!({ "type": "radial_gradient" }),
        samples! {
            "cx": 10, default "50%", not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "cy": 10, default "50%", not true:
                r#"invalid type: boolean `true`, expected a number or a percentage like "50%""#;
            "r": 10, default "50%", not []:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "fx": 10, default null, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "fy": 10, default null, not {}:
                r#"invalid type: map, expected a number or a percentage like "50%""#;
            "fr": 10, default 0, not "a":
                r#"expected a number or a percentage like "50%", found "a""#;
            "stops": [{ "color": "#ff0000" }], default [], not "red":
                r#"invalid type: string "red", expected a sequence"#;
            "units": "user_space_on_use", default "object_bounding_box", not true:
                "invalid type: boolean `true`, expected one of `object_bounding_box`, `user_space_on_use`";
            "spread_method": "repeat", default "pad", not 1:
                "invalid type: integer `1`, expected one of `pad`, `reflect`, `repeat`";
            "transform": { "matrix": [2, 0, 0, 2, 0, 0] }, default [], not 1:
                "invalid type: integer `1`, expected one of `matrix`, `translate`, `translate_x`, `translate_y`, `scale`, `scale_x`, `scale_y`, `rotate`, `rotate_at`, `skew`, `skew_x`, `skew_y`";
            "color_interpolation": "linear_rgb", default "srgb", not "rgb":
                "unknown variant `rgb`, expected `srgb` or `linear_rgb`";
        },
    )
}

fn stop() -> Object {
    Object {
        types: &["Stop"],
        names: ["stop", "stop"],
        scene: r#"{"type":"row","background":{"type":"linear_gradient","stops":[$]}}"#,
        path: "background.stops[0]",
        base: json!({}),
        is_base_valid: true,
        short_key: None,
        samples: samples! {
            "offset": 0.5, default 0, not 1.5: "expected a number from 0 to 1, found 1.5";
            "color": "#ff0000", default "#000000", not "reddish":
                r#"expected a CSS color, found "reddish""#;
            "opacity": 0.5, default 1, not (-1): "expected a number from 0 to 1, found -1";
            "offset_pct": 25 => { "offset": 0.25 }, default 0, not 101:
                "expected a number from 0 to 100, found 101";
        },
    }
}

fn pattern() -> Object {
    background(
        &["Pattern"],
        "pattern",
        json!({ "type": "pattern", "content": "<g/>" }),
        samples! {
            "content": "<path/>", default "", not 1: "invalid type: integer `1`, expected a string";
            "pattern_units": "user_space_on_use", default "object_bounding_box", not "user":
                "unknown variant `user`, expected `object_bounding_box` or `user_space_on_use`";
            "pattern_content_units": "object_bounding_box", default "user_space_on_use", not 1:
                "invalid type: integer `1`, expected one of `object_bounding_box`, `user_space_on_use`";
            "x": 10, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "y": 10, default 0, not true:
                r#"invalid type: boolean `true`, expected a number or a percentage like "50%""#;
            "width": 10, default 0, not []:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "height": "50%", default 0, not {}:
                r#"invalid type: map, expected a number or a percentage like "50%""#;
            "preserve_aspect_ratio": "x_min_y_min", default "meet", not "xMinYMin":
                r#"expected an alignment like "x_min_y_min", "meet" or "slice", or a list with both, found "xMinYMin""#;
            "view_box": [0, 0, 10, 20], default null, not [0, 0, 10]: "expected 4 values, found 3";
            "transform": { "matrix": [1, 0, 0, 1, 2, 3] }, default [], not "rotate":
                "`rotate` needs a value";
        },
    )
}

fn image() -> Object {
    background(
        &["ImagePaint"],
        "image",
        json!({ "type": "image", "source": "a.png" }),
        samples! {
            "source": "b.png", default "", not 1:
                r#"expected a URL or an object like { "svg": "..." }, found 1"#;
            "x": 0.25, default 0.5, not "50%": r#"expected a number from 0 to 1, found "50%""#;
            "y": 0.75, default 0.5, not true:
                "invalid type: boolean `true`, expected a number from 0 to 1";
            "width": 0.5, default 1, not "auto": r#"expected a number from 0 to 1, found "auto""#;
            "height": 0.5, default 1, not []:
                "invalid type: sequence, expected a number from 0 to 1";
            "cross_origin": "use_credentials", default null, not "none":
                "unknown variant `none`, expected `anonymous` or `use_credentials`";
            "position": "bottom_left" => { "x": 0, "y": 1 }, default "center", not [1, 2, 3]:
                "invalid type: sequence, expected one of `top_left`, `top_center`, `top_right`, `middle_left`, `center`, `middle_right`, `bottom_left`, `bottom_center`, `bottom_right`";
        },
    )
}

fn layer() -> Object {
    Object {
        short_key: Some("paint"),
        ..background(
            &["PaintLayer"],
            "layer",
            json!({ "type": "layer", "paint": "#ff0000" }),
            samples! {
                "paint": "#0000ff", default null, not 1:
                    "expected a CSS color or a paint object, found 1";
                "blend_mode": "multiply", default "normal", not "add":
                    "unknown variant `add`, expected one of `normal`, `darken`, `multiply`, `color_burn`, `lighten`, `screen`, `color_dodge`, `overlay`, `soft_light`, `hard_light`, `difference`, `exclusion`, `hue`, `saturation`, `color`, `luminosity`";
                "opacity": 0.5, default 1, not "1": r#"expected a number from 0 to 1, found "1""#;
            },
        )
    }
}
