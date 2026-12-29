use super::check_errors;

#[test]
fn errors_of_paints() {
    check_errors(
        "row",
        &[
            (
                r##""background": "#ggg""##,
                r##"background: expected a CSS color or a paint object, found "#ggg""##,
            ),
            (
                r#""background": true"#,
                "background: invalid type: boolean `true`, expected a CSS color or a paint object",
            ),
            (r#""background": {}"#, "background: missing field `type`"),
            (
                r#""background": { "type": "gradient" }"#,
                "background: unknown variant `gradient`, expected one of `linear_gradient`, \
                 `radial_gradient`, `pattern`, `image`, `layer`",
            ),
            (
                r#""background": { "type": "linear_gradient", "cx": 1 }"#,
                "background: `linear_gradient` has no property `cx`",
            ),
            (
                r#""background": { "type": "linear_gradient", "angle": "up" }"#,
                r#"background.angle: expected an angle in degrees or a side like "top" / "bottom_right", found "up""#,
            ),
            (
                r#""background": { "type": "linear_gradient", "x1": "auto" }"#,
                r#"background.x1: expected a number or a percentage like "50%", found "auto""#,
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [{ "offset": 2 }] }"#,
                "background.stops[0].offset: expected a number from 0 to 1, found 2",
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [{ "offset_pct": 101 }] }"#,
                "background.stops[0].offset_pct: expected a number from 0 to 100, found 101",
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": ["red"] }"#,
                r#"background.stops[0]: expected a stop object or a list like [0.5, "red"], found "red""#,
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [[0.5, "rde"]] }"#,
                r#"background.stops[0][1]: expected a number from 0 to 1 or a CSS color, found "rde""#,
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [["red", 2]] }"#,
                "background.stops[0][1]: expected a number from 0 to 1 or a CSS color, found 2",
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [[0.5, "red", 1, 1]] }"#,
                r#"background.stops[0]: expected a stop like [0.5, "red"], ["red", 0.8] or [0.5, "red", 0.8]"#,
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [["red", "blue"]] }"#,
                r#"background.stops[0]: expected a stop like [0.5, "red"], ["red", 0.8] or [0.5, "red", 0.8]"#,
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": { "color": "red" } }"#,
                "background.stops: invalid type: map, expected a sequence",
            ),
            (
                r#""background": { "type": "pattern" }"#,
                "background: missing field `content`",
            ),
            (
                r#""background": { "type": "pattern", "content": "", "view_box": [0, 0, 1] }"#,
                "background.view_box: expected 4 values, found 3",
            ),
            (
                r#""background": { "type": "pattern", "content": "", "preserve_aspect_ratio": "none" }"#,
                r#"background.preserve_aspect_ratio: expected an alignment like "x_min_y_min", "meet" or "slice", or a list with both, found "none""#,
            ),
            (
                r#""background": { "type": "pattern", "content": "", "preserve_aspect_ratio": ["slice", "x_min_y_min"] }"#,
                "background.preserve_aspect_ratio[0]: unknown variant `slice`, expected one of \
                 `align_none`, `x_min_y_min`, `x_mid_y_min`, `x_max_y_min`, `x_min_y_mid`, \
                 `x_mid_y_mid`, `x_max_y_mid`, `x_min_y_max`, `x_mid_y_max`, `x_max_y_max`",
            ),
            (
                r#""background": { "type": "image" }"#,
                "background: missing field `source`",
            ),
            (
                r#""background": { "type": "image", "source": "a.png", "position": "middle" }"#,
                "background.position: unknown variant `middle`, expected one of `top_left`, \
                 `top_center`, `top_right`, `middle_left`, `center`, `middle_right`, \
                 `bottom_left`, `bottom_center`, `bottom_right`",
            ),
            (
                r#""background": ["red", { "type": "layer" }]"#,
                "background[1]: missing field `paint`",
            ),
            (
                r#""background": { "type": "layer", "paint": ["red"] }"#,
                "background.paint: invalid type: sequence, expected a CSS color or a paint object",
            ),
            (
                r#""color": { "type": "layer", "paint": "red" }"#,
                "color: unknown variant `layer`, expected one of `linear_gradient`, \
                 `radial_gradient`, `pattern`, `image`",
            ),
            (
                r#""color": ["red"]"#,
                "color: invalid type: sequence, expected a CSS color or a paint object",
            ),
        ],
    );
}
