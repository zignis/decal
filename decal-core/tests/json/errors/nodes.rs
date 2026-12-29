use super::check_errors;

#[test]
fn errors_of_nodes() {
    check_errors(
        "row",
        &[
            (r#""gpa": 4"#, "`row` has no property `gpa`"),
            (r#""content": "a""#, "`row` has no property `content`"),
            (r#""Gap": 4"#, "`row` has no property `Gap`"),
            (r#""display": "flex""#, "`row` has no property `display`"),
            (
                r#""flex_direction": "column""#,
                "`row` has no property `flex_direction`",
            ),
            (
                r#""$schema": 4"#,
                "$schema: invalid type: integer `4`, expected a string",
            ),
            (
                r#""children": 4"#,
                "children: invalid type: integer `4`, expected a node object or a list of nodes",
            ),
            (
                r#""children": ["a"]"#,
                r#"children[0]: invalid type: string "a", expected a node object"#,
            ),
            (
                r#""children": [{ "type": "row" }, null]"#,
                "children[1]: invalid type: null, expected a node object",
            ),
            (r#""children": [{}]"#, "children[0]: missing field `type`"),
            (
                r#""children": { "type": "text" }"#,
                "children: missing field `content`",
            ),
            (
                r#""children": { "type": "path" }"#,
                "children: missing field `data`",
            ),
            (
                r#""children": { "type": "image", "size": 4 }"#,
                "children: missing field `source`",
            ),
        ],
    );

    check_errors(
        "text",
        &[
            (r#""gap": 4"#, "`text` has no property `gap`"),
            (r#""children": []"#, "`text` has no property `children`"),
            (
                r#""content": null"#,
                "content: invalid type: null, expected a string or a span object",
            ),
            (
                r#""content": 4"#,
                "content: expected a string or a span object, found 4",
            ),
            (
                r#""content": { "text": "a" }"#,
                "content: `span` has no property `text`",
            ),
            (
                r#""content": { "content": "a", "font_size": 4 }"#,
                "content: `span` has no property `font_size`",
            ),
            (
                r#""content": ["a", { "size": 4 }]"#,
                "content[1]: missing field `content`",
            ),
            (
                r#""content": ["a", ["b"]]"#,
                "content[1]: invalid type: sequence, expected a string or a span object",
            ),
        ],
    );

    check_errors(
        "image",
        &[
            (
                r#""source": 4, "size": 4"#,
                r#"source: expected a URL or an object like { "svg": "..." }, found 4"#,
            ),
            (
                r#""source": { "url": "a.png" }, "size": 4"#,
                "source: unknown variant `url`, expected `svg`",
            ),
            (
                r#""source": "a.png", "width": 4"#,
                "`image` needs a `width` and `height` in pixels or an `intrinsic_size`",
            ),
            (
                r#""source": "a.png", "size": "50%""#,
                "`image` needs a `width` and `height` in pixels or an `intrinsic_size`",
            ),
            (
                r#""source": "a.png", "size": 4, "fill": "red""#,
                "`image` has no property `fill`",
            ),
        ],
    );

    check_errors(
        "path",
        &[
            (
                r#""background": "red""#,
                "`path` has no property `background`",
            ),
            (
                r#""data": 4"#,
                r#"data: invalid type: integer `4`, expected SVG path data like "M0 0 L10 0" or points like { "polygon": [[0, 0]] }"#,
            ),
            (
                r#""data": "M0 0 L10""#,
                "data: invalid path data: unexpected end of stream",
            ),
            (
                r#""data": "M1e39 0""#,
                "data: path data has a number that is too large",
            ),
            (
                r#""data": { "points": [] }"#,
                "data: unknown variant `points`, expected `polyline` or `polygon`",
            ),
            (
                r#""data": { "polyline": [], "polygon": [] }"#,
                "data: `polyline` and `polygon` cannot be in the same object",
            ),
            (
                r#""data": { "polygon": [[0, 0], [1]] }"#,
                "data.polygon[1]: expected 2 values, found 1",
            ),
        ],
    );
}
