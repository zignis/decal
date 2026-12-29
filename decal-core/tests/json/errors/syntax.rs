use super::error;

#[test]
fn errors_have_a_path_and_a_pos() {
    let json = r##"{
    "type": "row",
    "children": [
        { "type": "text", "content": "a" },
        {
            "type": "column",
            "children": [{ "type": "text", "content": "b", "color": "#ggg" }]
        }
    ]
}"##;

    assert_eq!(
        error(json),
        r##"children[1].children[0].color: expected a CSS color or a paint object, found "#ggg" at line 7 column 74"##
    );
}

#[test]
fn errors_have_a_path_if_type_is_last_key() {
    for (json, expected) in [
        (
            r#"{ "children": [{ "children": [{ "type": "text" }], "type": "row" }], "type": "row" }"#,
            "children[0].children[0]: missing field `content` at line 1 column 48",
        ),
        (
            r#"{ "children": { "content": "a", "font_size": "1px", "type": "text" }, "type": "row" }"#,
            r#"children.font_size: expected a number, found "1px" at line 1 column 50"#,
        ),
        (
            r#"{ "background": { "stops": [{ "offset": 2 }], "type": "linear_gradient" }, "type": "row" }"#,
            "background.stops[0].offset: expected a number from 0 to 1, found 2 at line 1 column 73",
        ),
        (
            r#"{ "background": { "paint": { "x": 2, "type": "image" }, "type": "layer" }, "type": "row" }"#,
            "background.paint.x: expected a number from 0 to 1, found 2 at line 1 column 73",
        ),
        (
            r#"{ "gap": 4, "content": "a", "type": "text" }"#,
            "`text` has no property `gap` at line 1 column 44",
        ),
        (
            r#"{ "gpa": 4, "type": "row" }"#,
            "`node` has no property `gpa` at line 1 column 7",
        ),
    ] {
        assert_eq!(error(json), expected, "{json}");
    }
}

#[test]
fn errors_of_the_syntax_have_a_pos() {
    for (json, expected) in [
        (
            r#"{ "type": "row", }"#,
            "trailing comma at line 1 column 18",
        ),
        (
            r#"{ "type": "row", "children": [{ type: "row" }] }"#,
            "key must be a string at line 1 column 33",
        ),
        (
            r#"{ "type": "row" "gap": 4 }"#,
            "expected `,` or `}` at line 1 column 17",
        ),
        (
            r#"{ "type": "row""#,
            "EOF while parsing an object at line 1 column 15",
        ),
        (
            r#"{ "type": "row" } {}"#,
            "trailing characters at line 1 column 19",
        ),
    ] {
        assert_eq!(error(json), expected, "{json}");
    }
}

#[test]
fn a_scene_is_a_node() {
    for (json, expected) in [
        (
            "[]",
            "invalid type: sequence, expected a node object at line 1 column 2",
        ),
        (
            "null",
            "invalid type: null, expected a node object at line 1 column 4",
        ),
        ("{}", "missing field `type` at line 1 column 2"),
        (
            r#"{ "type": { "row": null } }"#,
            "type: `row` has no value at line 1 column 17",
        ),
        #[cfg(feature = "grid")]
        (
            r#"{ "type": null }"#,
            "type: invalid type: null, expected one of `block`, `flex`, `column`, `row`, `grid`, \
             `text`, `image`, `path` at line 1 column 14",
        ),
        #[cfg(feature = "grid")]
        (
            r#"{ "type": "div" }"#,
            "type: unknown variant `div`, expected one of `block`, `flex`, `column`, `row`, \
             `grid`, `text`, `image`, `path` at line 1 column 15",
        ),
    ] {
        assert_eq!(error(json), expected, "{json}");
    }
}
