use super::check_errors;

const TRACK: &str =
    r#"expected a track like 100, "50%", "1fr", "auto" or { "minmax": [100, "1fr"] }"#;
const TEMPLATE_TRACK: &str =
    r#"expected a track like "1fr" or { "repeat": { "count": 3, "tracks": "1fr" } }"#;
const REPETITION: &str = r#"expected an object like { "count": 3, "tracks": "1fr" }"#;

#[test]
fn errors_of_grids() {
    check_errors(
        "grid",
        &[
            (
                r#""flex_wrap": "wrap""#,
                "`grid` has no property `flex_wrap`",
            ),
            (
                r#""grid_auto_rows": ["2 fr"]"#,
                &format!(r#"grid_auto_rows[0]: {TRACK}, found "2 fr""#),
            ),
            (
                r#""grid_auto_rows": "inffr""#,
                &format!(r#"grid_auto_rows: {TRACK}, found "inffr""#),
            ),
            (
                r#""grid_auto_rows": { "auto": null }"#,
                "grid_auto_rows: unknown variant `auto`, expected one of `minmax`, `fit_content`, \
                 `flex`",
            ),
            (
                r#""grid_auto_rows": { "repeat": { "count": 2, "tracks": 1 } }"#,
                "grid_auto_rows: unknown variant `repeat`, expected one of `minmax`, \
                 `fit_content`, `flex`",
            ),
            (
                r#""grid_auto_rows": { "minmax": [100] }"#,
                "grid_auto_rows.minmax: expected 2 values, found 1",
            ),
            (
                r#""grid_auto_rows": { "minmax": ["1fr", 100] }"#,
                r#"grid_auto_rows.minmax[0]: expected a size like 100, "50%" or "auto", found "1fr""#,
            ),
            (
                r#""grid_auto_rows": { "minmax": [100, "1 fr"] }"#,
                r#"grid_auto_rows.minmax[1]: expected a size like 100, "50%", "1fr" or "auto", found "1 fr""#,
            ),
            (
                r#""grid_auto_rows": { "fit_content": "auto" }"#,
                r#"grid_auto_rows.fit_content: expected a number or a percentage like "50%", found "auto""#,
            ),
            (
                r#""grid_template_rows": ["1fr", "2 fr"]"#,
                &format!(r#"grid_template_rows[1]: {TEMPLATE_TRACK}, found "2 fr""#),
            ),
            (
                r#""grid_template_rows": [["1fr", "2fr"]]"#,
                &format!("grid_template_rows[0]: invalid type: sequence, {TEMPLATE_TRACK}"),
            ),
            (
                r#""grid_template_rows": { "repeat": 2 }"#,
                &format!("grid_template_rows.repeat: invalid type: integer `2`, {REPETITION}"),
            ),
            (
                r#""grid_template_rows": { "repeat": [2, "1fr", []] }"#,
                &format!("grid_template_rows.repeat: invalid type: sequence, {REPETITION}"),
            ),
            (
                r#""grid_template_rows": { "repeat": { "count": 2 } }"#,
                "grid_template_rows.repeat: missing field `tracks`",
            ),
            (
                r#""grid_template_rows": { "repeat": { "count": "auto", "tracks": 1 } }"#,
                r#"grid_template_rows.repeat.count: expected a number of repetitions, "auto_fill" or "auto_fit", found "auto""#,
            ),
            (
                r#""grid_template_rows": { "repeat": { "count": 2, "tracks": ["1fr", "2 fr"] } }"#,
                &format!(r#"grid_template_rows.repeat.tracks[1]: {TRACK}, found "2 fr""#),
            ),
            (
                r#""grid_template_rows": { "repeat": { "count": 2, "tracks": 1, "gap": 4 } }"#,
                "grid_template_rows.repeat.gap: unknown field `gap`, expected one of `count`, \
                 `tracks`, `line_names`",
            ),
            (
                r#""grid_template_rows": { "repeat": { "count": 2, "tracks": 1 }, "minmax": [1, 2] }"#,
                "grid_template_rows: `repeat` and `minmax` cannot be in the same object",
            ),
            (
                r#""grid_auto_flow": "dense""#,
                "grid_auto_flow: unknown variant `dense`, expected one of `row`, `column`, \
                 `row_dense`, `column_dense`",
            ),
            (
                r#""grid_template_areas": { "name": "a" }"#,
                "grid_template_areas: missing field `row_start`",
            ),
            (
                r#""grid_template_areas": { "name": "a", "row_start": -1 }"#,
                "grid_template_areas.row_start: expected a whole number from 0 to 65535, found -1",
            ),
            (
                r#""grid_template_areas": ["a", 1, 2, 3, 4]"#,
                r#"grid_template_areas[0]: invalid type: string "a", expected an area object"#,
            ),
            (
                r#""grid_template_areas": [["a", 1, 2, 3, 4]]"#,
                "grid_template_areas[0]: invalid type: sequence, expected an area object",
            ),
            (
                r#""grid_template_row_names": ["a"]"#,
                r#"grid_template_row_names[0]: invalid type: string "a", expected a sequence"#,
            ),
            (
                r#""grid_row": 1"#,
                "grid_row: invalid type: integer `1`, expected one of `auto`, `line`, `span`, \
                 `named_line`, `named_span`",
            ),
            (
                r#""grid_row": { "lines": 1 }"#,
                "grid_row: unknown variant `lines`, expected one of `auto`, `line`, `span`, \
                 `named_line`, `named_span`",
            ),
            (
                r#""grid_row": { "line": 32768 }"#,
                "grid_row.line: expected a whole number from -32768 to 32767, found 32768",
            ),
            (
                r#""grid_row": { "named_span": ["main", -1] }"#,
                "grid_row.named_span[1]: expected a whole number from 0 to 65535, found -1",
            ),
            (r#""grid_row": "span""#, "grid_row: `span` needs a value"),
            (
                r#""grid_row": { "auto": null }"#,
                "grid_row: `auto` has no value",
            ),
            (
                r#""grid_row": { "line": 1, "span": 2 }"#,
                "grid_row: `line` and `span` cannot be in the same object",
            ),
            (
                r#""grid_row": { "named_line": "main" }"#,
                r#"grid_row.named_line: expected a list with 2 values, found "main""#,
            ),
            (
                r#""grid_row": { "named_span": ["main", 1, 2] }"#,
                "grid_row.named_span: expected 2 values, found 3",
            ),
            (
                r#""grid_row": [{ "line": 1 }, "auto", "auto"]"#,
                "grid_row: expected 1 to 2 values, found 3",
            ),
        ],
    );
}
