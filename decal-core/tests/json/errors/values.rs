use super::check_errors;

#[test]
fn errors_of_values() {
    check_errors(
        "row",
        &[
            (
                r#""width": "50""#,
                r#"width: expected a number, a percentage like "50%" or "auto", found "50""#,
            ),
            (
                r#""width": "50 %""#,
                r#"width: expected a number, a percentage like "50%" or "auto", found "50 %""#,
            ),
            (
                r#""width": "inf%""#,
                r#"width: expected a number, a percentage like "50%" or "auto", found "inf%""#,
            ),
            (
                r#""width": true"#,
                r#"width: invalid type: boolean `true`, expected a number, a percentage like "50%" or "auto""#,
            ),
            (
                r#""width": 1e39"#,
                r#"width: expected a number, a percentage like "50%" or "auto", found 1e39"#,
            ),
            (
                r#""padding": "auto""#,
                r#"padding: expected a number or a percentage like "50%", found "auto""#,
            ),
            (
                r#""padding": [1, "x"]"#,
                r#"padding[1]: expected a number or a percentage like "50%", found "x""#,
            ),
            (
                r#""padding": [1, 2, 3, 4, 5]"#,
                "padding: expected 1 to 4 values, found 5",
            ),
            (r#""gap": []"#, "gap: expected 1 to 2 values, found 0"),
            (
                r#""opacity": 50"#,
                "opacity: expected a number from 0 to 1, found 50",
            ),
            (
                r#""opacity": -0.5"#,
                "opacity: expected a number from 0 to 1, found -0.5",
            ),
            (
                r#""font_size": "10px""#,
                r#"font_size: expected a number, found "10px""#,
            ),
            (
                r#""font_size": 1e39"#,
                "font_size: expected a number, found 1e39",
            ),
            (
                r#""font_weight": "heavy""#,
                r#"font_weight: expected a number or a font weight like "bold", found "heavy""#,
            ),
            (
                r#""font_weight": 400.5"#,
                r#"font_weight: expected a number or a font weight like "bold", found 400.5"#,
            ),
            (
                r#""font_weight": 65536"#,
                r#"font_weight: expected a number or a font weight like "bold", found 65536"#,
            ),
            (
                r#""font_weight": { "bold": null }"#,
                r#"font_weight: invalid type: map, expected a number or a font weight like "bold""#,
            ),
            (
                r#""font_features": "ss01""#,
                r#"font_features: expected an object like { "ss01": 1 }, found "ss01""#,
            ),
            (
                r#""font_features": ["ss01"]"#,
                r#"font_features: invalid type: sequence, expected an object like { "ss01": 1 }"#,
            ),
            (
                r#""font_features": { "ss1": 1 }"#,
                r#"font_features: expected a tag of 4 characters, found "ss1""#,
            ),
            (
                r#""font_features": { "abc?": "1" }"#,
                r#"font_features.abc?: invalid type: string "1", expected a whole number from 0 to 4294967295"#,
            ),
            (
                r#""font_features": { "éé": 1 }"#,
                r#"font_features: expected a tag of 4 characters, found "éé""#,
            ),
            (
                r#""font_features": { "ss01": -1 }"#,
                "font_features.ss01: expected a whole number from 0 to 4294967295, found -1",
            ),
            (
                r#""font_features": { "ss01": true }"#,
                "font_features.ss01: invalid type: boolean `true`, expected a whole number from 0 \
                 to 4294967295",
            ),
            (
                r#""tab_size": 2.5"#,
                "tab_size: expected a whole number from 0 to 65535, found 2.5",
            ),
            (
                r#""ellipsize": 2"#,
                "ellipsize: invalid type: integer `2`, expected one of `none`, `start`, `middle`, \
                 `end`",
            ),
            (r#""ellipsize": "end""#, "ellipsize: `end` needs a value"),
            (
                r#""ellipsize": { "none": null }"#,
                "ellipsize: `none` has no value",
            ),
            (
                r#""ellipsize": { "start": 1, "end": 1 }"#,
                "ellipsize: `start` and `end` cannot be in the same object",
            ),
            (
                r#""ellipsize": { "end": 1.5 }"#,
                "ellipsize.end: expected a whole number of at least 0, found 1.5",
            ),
            (
                r#""ellipsize": { "end": "2" }"#,
                r#"ellipsize.end: invalid type: string "2", expected a whole number of at least 0"#,
            ),
            (
                r#""ellipsize": { "end": -1 }"#,
                "ellipsize.end: expected a whole number of at least 0, found -1",
            ),
            (
                r#""aspect_ratio": "16:9""#,
                r#"aspect_ratio: expected a number or a ratio like "square" / "sixteen_nine", found "16:9""#,
            ),
            (
                r#""visible": 1"#,
                "visible: invalid type: integer `1`, expected a boolean",
            ),
            (
                r#""position": "fixed""#,
                "position: unknown variant `fixed`, expected `relative` or `absolute`",
            ),
            (
                r#""position": true"#,
                "position: invalid type: boolean `true`, expected one of `relative`, `absolute`",
            ),
            (
                r#""position": { "absolute": null }"#,
                "position: `absolute` has no value",
            ),
            (
                r#""align_items": "flex-start""#,
                "align_items: unknown variant `flex-start`, expected one of `start`, `end`, \
                 `flex_start`, `flex_end`, `center`, `baseline`, `stretch`",
            ),
        ],
    );
}
