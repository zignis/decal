use super::{
    check_errors,
    error,
};

#[test]
fn keys_cannot_be_repeated() {
    for (json, expected) in [
        (
            r#"{ "type": "row", "type": "row" }"#,
            "duplicate field `type`",
        ),
        (
            r#"{ "type": "row", "gap": 1, "gap": 1 }"#,
            "duplicate field `gap`",
        ),
        (
            r#"{ "gap": 1, "type": "row", "gap": null }"#,
            "duplicate field `gap`",
        ),
        (
            r#"{ "type": "row", "children": [], "children": [] }"#,
            "duplicate field `children`",
        ),
        (
            r#"{ "type": "row", "$schema": "a", "$schema": "a" }"#,
            "duplicate field `$schema`",
        ),
        (
            r#"{ "type": "text", "content": { "content": "a", "content": "a" } }"#,
            "content: duplicate field `content`",
        ),
        (
            r#"{ "type": "row", "background": { "type": "image", "source": "a", "type": "image" } }"#,
            "background: duplicate field `type`",
        ),
        (
            r#"{ "type": "row", "background": { "x": 1, "type": "image", "source": "a", "x": 1 } }"#,
            "background: duplicate field `x`",
        ),
        (
            r#"{ "type": "row", "background": { "x": 1, "x": 1, "type": "image", "source": "a" } }"#,
            "background: duplicate field `x`",
        ),
        (
            r#"{ "type": "row", "background": { "stops": [{ "color": "red", "color": "red" }], "type": "linear_gradient" } }"#,
            "background.stops[0]: duplicate field `color`",
        ),
        (
            r#"{ "type": "row", "fx": { "blur": 1, "blur": 1 } }"#,
            "fx: duplicate field `blur`",
        ),
        (
            r#"{ "type": "row", "fx": { "drop_shadow": { "dx": 1, "dx": 1 } } }"#,
            "fx.drop_shadow: duplicate field `dx`",
        ),
        (
            r#"{ "type": "row", "fx": { "primitives": [{ "type": "tile", "result": "a", "result": "a" }] } }"#,
            "fx.primitives[0]: duplicate field `result`",
        ),
        (
            r#"{ "type": "row", "fx": { "primitives": [{ "type": "merge", "inputs": [], "inputs": [] }] } }"#,
            "fx.primitives[0]: duplicate field `inputs`",
        ),
        (
            r#"{ "type": "row", "font_features": { "ss01": null, "ss01": 1 } }"#,
            "font_features: duplicate field `ss01`",
        ),
        (
            r#"{ "type": "row", "transform": { "rotate": 1, "rotate": 1 } }"#,
            "transform: duplicate field `rotate`",
        ),
    ] {
        let error = error(json);
        let (message, _) = error.split_once(" at line 1 column ").unwrap();
        assert_eq!(message, expected, "{json}");
    }
}

#[test]
fn keys_cannot_contradict_each_other() {
    check_errors(
        "row",
        &[
            (
                r#""bg": "red", "background": "red""#,
                "`bg` and `background` cannot be in the same object",
            ),
            (
                r#""background": { "type": "linear_gradient", "stops": [{ "offset": 0, "offset_pct": 0 }] }"#,
                "background.stops[0]: `offset` and `offset_pct` cannot be in the same object",
            ),
            (
                r#""fx": { "blur": 4, "sepia": 1 }"#,
                "fx: `blur` and `sepia` cannot be in the same object",
            ),
            (
                r#""fx": { "primitives": [], "blur": 4 }"#,
                "fx: `primitives` and `blur` cannot be in the same object",
            ),
            (
                r#""fx": { "primitives": [{ "type": "color_matrix", "saturate": 1, "hue_rotate": 1 }] }"#,
                "fx.primitives[0]: `saturate` and `hue_rotate` cannot be in the same object",
            ),
            (
                r#""fx": { "primitives": [{ "type": "color_matrix", "matrix": "identity", "saturate": 1 }] }"#,
                "fx.primitives[0]: `matrix` and `saturate` cannot be in the same object",
            ),
        ],
    );
}
