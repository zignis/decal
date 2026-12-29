use super::check_errors;

const TRANSFORMS: &str = "expected one of `matrix`, `translate`, `translate_x`, `translate_y`, \
    `scale`, `scale_x`, `scale_y`, `rotate`, `rotate_origin`, `rotate_at`, \
    `rotate_x`, `rotate_y`, `skew`, `skew_x`, `skew_y`";

#[test]
fn errors_of_transforms() {
    check_errors(
        "row",
        &[
            (
                r#""transform": 45"#,
                &format!("transform: invalid type: integer `45`, {TRANSFORMS}"),
            ),
            (
                r#""transform": [{ "rotate": 4 }, 45]"#,
                &format!("transform[1]: invalid type: integer `45`, {TRANSFORMS}"),
            ),
            (
                r#""transform": {}"#,
                &format!("transform: invalid type: map, {TRANSFORMS}"),
            ),
            (
                r#""transform": "rotate(45)""#,
                &format!("transform: unknown variant `rotate(45)`, {TRANSFORMS}"),
            ),
            (
                r#""transform": { "rotat": 45 }"#,
                &format!("transform: unknown variant `rotat`, {TRANSFORMS}"),
            ),
            (
                r#""transform": "rotate""#,
                "transform: `rotate` needs a value",
            ),
            (
                r#""transform": { "rotate": 45, "scale": 2 }"#,
                "transform: `rotate` and `scale` cannot be in the same object",
            ),
            (
                r#""transform": { "rotate": null }"#,
                "transform.rotate: invalid type: null, expected a number",
            ),
            (
                r#""transform": { "translate": [1, 2, 3] }"#,
                "transform.translate: expected 1 to 2 values, found 3",
            ),
            (
                r#""transform": { "rotate_at": [1, 2] }"#,
                "transform.rotate_at: expected 3 values, found 2",
            ),
            (
                r#""transform": { "matrix": [1, 0, 0, 1] }"#,
                "transform.matrix: expected 6 values, found 4",
            ),
            (
                r#""transform": [{ "rotate": 4 }, { "matrix": [1, 0, 0, 1, 0, 0] }]"#,
                "transform: `matrix` must be the first transform",
            ),
            (
                r#""background": { "type": "linear_gradient", "transform": { "rotate_x": 4 } }"#,
                "background.transform: unknown variant `rotate_x`, expected one of `matrix`, \
                 `translate`, `translate_x`, `translate_y`, `scale`, `scale_x`, `scale_y`, \
                 `rotate`, `rotate_at`, `skew`, `skew_x`, `skew_y`",
            ),
        ],
    );
}
