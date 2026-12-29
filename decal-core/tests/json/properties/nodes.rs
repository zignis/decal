use super::object::Object;
use serde_json::json;

const NODE: &[&str] = &["LayoutStyle", "Appearance", "Typography", "NodeOptions"];

pub fn objects() -> Vec<Object> {
    vec![
        layout(),
        grid(),
        appearance(),
        typography(),
        block(),
        text(),
        image(),
        path(),
        span(),
    ]
}

fn node(types: &'static [&'static str], name: &'static str, samples: Vec<super::Sample>) -> Object {
    Object {
        types,
        names: [name, "node"],
        scene: "$",
        path: "",
        base: json!({ "type": name }),
        is_base_valid: true,
        short_key: None,
        samples,
    }
}

fn layout() -> Object {
    node(
        NODE,
        "row",
        samples! {
            "width": 10, default "auto", not "a":
                r#"expected a number, a percentage like "50%" or "auto", found "a""#;
            "height": "50%", default "auto", not true:
                r#"invalid type: boolean `true`, expected a number, a percentage like "50%" or "auto""#;
            "min_width": 10, default "auto", not "10px":
                r#"expected a number, a percentage like "50%" or "auto", found "10px""#;
            "min_height": 10, default "auto", not []:
                r#"invalid type: sequence, expected a number, a percentage like "50%" or "auto""#;
            "max_width": 10, default "auto", not {}:
                r#"invalid type: map, expected a number, a percentage like "50%" or "auto""#;
            "max_height": 10, default "auto", not " 1%":
                r#"expected a number, a percentage like "50%" or "auto", found " 1%""#;
            "size": [10, 20] => { "width": 10, "height": 20 }, default "auto", not "a":
                r#"expected a number, a percentage like "50%" or "auto", found "a""#;
            "min_size": [10, 20] => { "min_width": 10, "min_height": 20 }, default "auto", not [1, "a"]:
                r#"[1]: expected a number, a percentage like "50%" or "auto", found "a""#;
            "max_size": [10, 20] => { "max_width": 10, "max_height": 20 }, default "auto", not [[1], 1]:
                r#"[0]: invalid type: sequence, expected a number, a percentage like "50%" or "auto""#;
            "aspect_ratio": 1.5, default null, not "wide":
                r#"expected a number or a ratio like "square" / "sixteen_nine", found "wide""#;
            "position": "absolute", default "relative", not "fixed":
                "unknown variant `fixed`, expected `relative` or `absolute`";
            "margin": [1, 2, 3, 4], default 0, not "a":
                r#"expected a number, a percentage like "50%" or "auto", found "a""#;
            "margin_x": [5, 6] => { "margin": [0, 6, 0, 5] }, default 0, not [1, "a"]:
                r#"[1]: expected a number, a percentage like "50%" or "auto", found "a""#;
            "margin_y": [5, 6] => { "margin": [5, 0, 6] }, default 0, not true:
                r#"invalid type: boolean `true`, expected a number, a percentage like "50%" or "auto""#;
            "margin_top": 7 => { "margin": [7, 0, 0] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number, a percentage like "50%" or "auto""#;
            "margin_right": 7 => { "margin": [0, 7, 0, 0] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number, a percentage like "50%" or "auto""#;
            "margin_bottom": 7 => { "margin": [0, 0, 7] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number, a percentage like "50%" or "auto""#;
            "margin_left": 7 => { "margin": [0, 0, 0, 7] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number, a percentage like "50%" or "auto""#;
            "padding": [1, 2, 3, 4], default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "padding_x": [5, 6] => { "padding": [0, 6, 0, 5] }, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "padding_y": [5, 6] => { "padding": [5, 0, 6] }, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "padding_top": 7 => { "padding": [7, 0, 0] }, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "padding_right": 7 => { "padding": [0, 7, 0, 0] }, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "padding_bottom": 7 => { "padding": [0, 0, 7] }, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "padding_left": 7 => { "padding": [0, 0, 0, 7] }, default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "border_width": [1, 2, 3, 4], default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "border_x_width": [5, 6] => { "border_width": [0, 6, 0, 5] }, default 0, not "thin":
                r#"expected a number or a percentage like "50%", found "thin""#;
            "border_y_width": [5, 6] => { "border_width": [5, 0, 6] }, default 0, not "thin":
                r#"expected a number or a percentage like "50%", found "thin""#;
            "border_top_width": 7 => { "border_width": [7, 0, 0] }, default 0, not "thin":
                r#"expected a number or a percentage like "50%", found "thin""#;
            "border_right_width": 7 => { "border_width": [0, 7, 0, 0] }, default 0, not "thin":
                r#"expected a number or a percentage like "50%", found "thin""#;
            "border_bottom_width": 7 => { "border_width": [0, 0, 7] }, default 0, not "thin":
                r#"expected a number or a percentage like "50%", found "thin""#;
            "border_left_width": 7 => { "border_width": [0, 0, 0, 7] }, default 0, not "thin":
                r#"expected a number or a percentage like "50%", found "thin""#;
            "overflow": "hidden", default "visible", not "scroll":
                "unknown variant `scroll`, expected `visible` or `hidden`";
            "overflow_x": "hidden" => { "overflow": ["hidden", "visible"] }, default "visible", not "scroll":
                "unknown variant `scroll`, expected `visible` or `hidden`";
            "overflow_y": "hidden" => { "overflow": ["visible", "hidden"] }, default "visible", not ["hidden"]:
                "invalid type: sequence, expected one of `visible`, `hidden`";
            "gap": [4, 8], default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "align_items": "center", default null, not "middle":
                "unknown variant `middle`, expected one of `start`, `end`, `flex_start`, `flex_end`, `center`, `baseline`, `stretch`";
            "align_content": "end", default null, not 1:
                "invalid type: integer `1`, expected one of `start`, `end`, `flex_start`, `flex_end`, `center`, `stretch`, `space_between`, `space_evenly`, `space_around`";
            "justify_content": "space_between", default null, not "space-between":
                "unknown variant `space-between`, expected one of `start`, `end`, `flex_start`, `flex_end`, `center`, `stretch`, `space_between`, `space_evenly`, `space_around`";
            "flex_wrap": "wrap", default "no_wrap", not true:
                "invalid type: boolean `true`, expected one of `no_wrap`, `wrap`, `wrap_reverse`";
            "align_self": "center", default null, not "auto":
                "unknown variant `auto`, expected one of `start`, `end`, `flex_start`, `flex_end`, `center`, `baseline`, `stretch`";
            "flex_basis": "50%", default "auto", not "content":
                r#"expected a number, a percentage like "50%" or "auto", found "content""#;
            "flex_grow": 2, default 0, not "1": r#"expected a number, found "1""#;
            "flex_shrink": 0.5, default 1, not true:
                "invalid type: boolean `true`, expected a number";
            "reversed": true, default false, not 1: "invalid type: integer `1`, expected a boolean";
            "hidden": true, default false, not "true":
                r#"invalid type: string "true", expected a boolean"#;
        },
    )
}

fn grid() -> Object {
    node(
        NODE,
        "grid",
        samples! {
            "justify_self": "center", default null, not "middle":
                "unknown variant `middle`, expected one of `start`, `end`, `flex_start`, `flex_end`, `center`, `baseline`, `stretch`";
            "grid_row": { "line": 2 }, default "auto", not 1.5:
                "invalid type: floating point `1.5`, expected one of `auto`, `line`, `span`, `named_line`, `named_span`";
            "grid_column": [{ "line": 1 }, { "span": 2 }], default "auto", not ["auto", 3]:
                "[1]: invalid type: integer `3`, expected one of `auto`, `line`, `span`, `named_line`, `named_span`";
            "grid_template_rows": [10, "1fr"], default [], not "1 fr":
                r#"expected a track like "1fr" or { "repeat": { "count": 3, "tracks": "1fr" } }, found "1 fr""#;
            "grid_template_columns": ["50%", "auto"], default [], not true:
                r#"invalid type: boolean `true`, expected a track like "1fr" or { "repeat": { "count": 3, "tracks": "1fr" } }"#;
            "grid_auto_rows": 20, default [], not "a":
                r#"expected a track like 100, "50%", "1fr", "auto" or { "minmax": [100, "1fr"] }, found "a""#;
            "grid_auto_columns": "min_content", default [], not [1, "a"]:
                r#"[1]: expected a track like 100, "50%", "1fr", "auto" or { "minmax": [100, "1fr"] }, found "a""#;
            "grid_auto_flow": "column", default "row", not "dense":
                "unknown variant `dense`, expected one of `row`, `column`, `row_dense`, `column_dense`";
            "grid_template_areas": { "name": "a", "row_start": 1, "row_end": 2, "column_start": 1, "column_end": 2 }, default [], not "a":
                r#"invalid type: string "a", expected an area object"#;
            "grid_template_column_names": [["a"], ["b", "c"]], default [], not "a":
                r#"invalid type: string "a", expected a sequence"#;
            "grid_template_row_names": [["a"], []], default [], not ["a"]:
                r#"[0]: invalid type: string "a", expected a sequence"#;
            "justify_items": "end", default null, not "left":
                "unknown variant `left`, expected one of `start`, `end`, `flex_start`, `flex_end`, `center`, `baseline`, `stretch`";
        },
    )
}

fn appearance() -> Object {
    node(
        NODE,
        "column",
        samples! {
            "background": "#ff0000", default [], not "reddish":
                r#"expected a CSS color or a paint object, found "reddish""#;
            "bg": "#0000ff" => { "background": "#0000ff" }, default [], not 1:
                "expected a CSS color or a paint object, found 1";
            "border": ["#ff0000", "#0000ff"], default [], not ["#ff0000", 1]:
                "[1]: expected a CSS color or a paint object, found 1";
            "border_style": "dotted", default "solid", not "groove":
                "unknown variant `groove`, expected one of `solid`, `dashed`, `dotted`, `double`";
            "corner_radius": [1, 2, 3, 4], default 0, not "auto":
                r#"expected a number or a percentage like "50%", found "auto""#;
            "corner_top_left_radius": 7 => { "corner_radius": [7, 0, 0] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "corner_top_right_radius": 7 => { "corner_radius": [0, 7, 0, 0] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "corner_bottom_right_radius": 7 => { "corner_radius": [0, 0, 7] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "corner_bottom_left_radius": 7 => { "corner_radius": [0, 0, 0, 7] }, default 0, not [1]:
                r#"invalid type: sequence, expected a number or a percentage like "50%""#;
            "transform": { "rotate": 45 }, default [], not { "turn": 45 }:
                "unknown variant `turn`, expected one of `matrix`, `translate`, `translate_x`, `translate_y`, `scale`, `scale_x`, `scale_y`, `rotate`, `rotate_origin`, `rotate_at`, `rotate_x`, `rotate_y`, `skew`, `skew_x`, `skew_y`";
            "visible": false, default true, not 0: "invalid type: integer `0`, expected a boolean";
            "opacity": 0.5, default 1, not 1.5: "expected a number from 0 to 1, found 1.5";
            "blend_mode": "multiply", default "normal", not "add":
                "unknown variant `add`, expected one of `normal`, `darken`, `multiply`, `color_burn`, `lighten`, `screen`, `color_dodge`, `overlay`, `soft_light`, `hard_light`, `difference`, `exclusion`, `hue`, `saturation`, `color`, `luminosity`";
            "fx": { "blur": 4 }, default [], not 4:
                r#"expected a filter object like { "blur": 4 }, found 4"#;
            "backdrop_fx": { "blur": 4 }, default [], not { "blur": "a" }:
                r#".blur: expected a number, found "a""#;
        },
    )
}

fn typography() -> Object {
    node(
        NODE,
        "flex",
        samples! {
            "color": "#ff0000", default null, not "reddish":
                r#"expected a CSS color or a paint object, found "reddish""#;
            "font_family": "IBMPlexSans", default null, not 1:
                "invalid type: integer `1`, expected a string";
            "font_size": 20, default null, not "20": r#"expected a number, found "20""#;
            "line_height": 1.5, default null, not "normal": r#"expected a number, found "normal""#;
            "font_weight": 650, default null, not 1.5:
                r#"expected a number or a font weight like "bold", found 1.5"#;
            "font_style": "italic", default null, not "slanted":
                "unknown variant `slanted`, expected one of `normal`, `italic`, `oblique`";
            "letter_spacing": 0.1, default null, not true:
                "invalid type: boolean `true`, expected a number";
            "font_features": { "ss01": 1 }, default null, not { "ss1": 1 }:
                r#"expected a tag of 4 characters, found "ss1""#;
            "tab_size": 4, default null, not (-1):
                "expected a whole number from 0 to 65535, found -1";
            "text_align": "center", default null, not "middle":
                "unknown variant `middle`, expected one of `left`, `right`, `center`, `justified`, `end`";
            "text_wrap": "glyph", default null, not false:
                "invalid type: boolean `false`, expected one of `none`, `glyph`, `word`, `word_or_glyph`";
            "ellipsize": { "end": 1 }, default null, not { "end": -1 }:
                ".end: expected a whole number of at least 0, found -1";
        },
    )
}

fn block() -> Object {
    node(
        NODE,
        "block",
        samples! {
            "display": "flex", default "block", not "inline":
                "unknown variant `inline`, expected one of `block`, `flex`, `grid`, `none`";
            "flex_direction": "column", default "row", not "col":
                "unknown variant `col`, expected one of `row`, `column`, `row_reverse`, `column_reverse`";
        },
    )
}

fn text() -> Object {
    let base = json!({ "type": "text", "content": "a" });

    Object {
        base,
        ..node(
            &["TextMeta", "NodeOptions"],
            "text",
            samples! {
                "content": ["b", "c"], default [], not 1:
                    "expected a string or a span object, found 1";
                "stencil": "#ff0000", default [], not "reddish":
                    r#"expected a CSS color or a paint object, found "reddish""#;
                "stencil_scope": "vector_glyphs", default "all_glyphs", not true:
                    "invalid type: boolean `true`, expected one of `vector_glyphs`, `all_glyphs`";
                "stencil_type": "luminance", default "alpha", not "Alpha":
                    "unknown variant `Alpha`, expected `alpha` or `luminance`";
            },
        )
    }
}

fn image() -> Object {
    let base = json!({ "type": "image", "source": "a.png", "width": 8, "height": 4 });

    Object {
        base,
        ..node(
            &["ImageMeta", "NodeOptions"],
            "image",
            samples! {
                "source": "b.png", default "", not 1:
                    r#"expected a URL or an object like { "svg": "..." }, found 1"#;
                "cross_origin": "anonymous", default null, not true:
                    "invalid type: boolean `true`, expected one of `anonymous`, `use_credentials`";
                "intrinsic_size": [16, 9], default [8, 4], not "auto":
                    r#"expected a number, found "auto""#;
            },
        )
    }
}

fn path() -> Object {
    let base = json!({ "type": "path", "data": "M0 0 L1 1" });

    Object {
        base,
        ..node(
            &["PathMeta", "NodeOptions"],
            "path",
            samples! {
                "data": "M0 0 L2 2 Z", default "", not 1:
                    r#"invalid type: integer `1`, expected SVG path data like "M0 0 L10 0" or points like { "polygon": [[0, 0]] }"#;
                "fill": "#ff0000", default "none", not "reddish":
                    r#"expected a CSS color or a paint object, found "reddish""#;
                "fill_rule": "even_odd", default "non_zero", not "evenodd":
                    "unknown variant `evenodd`, expected `non_zero` or `even_odd`";
                "stroke": "#ff0000", default "none", not 1:
                    "expected a CSS color or a paint object, found 1";
                "stroke_width": 2.5, default 1, not "1": r#"expected a number, found "1""#;
                "stroke_cap": "round", default "butt", not "flat":
                    "unknown variant `flat`, expected one of `butt`, `round`, `square`";
                "stroke_join": "bevel", default "miter", not "arcs":
                    "unknown variant `arcs`, expected one of `miter`, `round`, `bevel`";
            },
        )
    }
}

fn span() -> Object {
    Object {
        types: &["TextSpan"],
        names: ["span", "span"],
        scene: r#"{"type":"text","content":["a",$]}"#,
        path: "content[1]",
        base: json!({ "content": "b" }),
        is_base_valid: true,
        short_key: Some("content"),
        samples: samples! {
            "content": "c" => { "content": "c" }, default "", not 1:
                "invalid type: integer `1`, expected a string";
            "family": "IBMPlexSans", default null, not 1:
                "invalid type: integer `1`, expected a string";
            "size": 20, default null, not "20": r#"expected a number, found "20""#;
            "line_height": 1.5, default null, not "normal":
                r#"expected a number, found "normal""#;
            "weight": 650, default null, not 1.5:
                r#"expected a number or a font weight like "bold", found 1.5"#;
            "color": "#ff0000", default null, not "reddish":
                r#"expected a CSS color or a paint object, found "reddish""#;
            "style": "italic", default null, not "slanted":
                "unknown variant `slanted`, expected one of `normal`, `italic`, `oblique`";
            "letter_spacing": 0.1, default null, not true:
                "invalid type: boolean `true`, expected a number";
            "features": { "ss01": 1 }, default null, not { "ss1": 1 }:
                r#"expected a tag of 4 characters, found "ss1""#;
            "ellipsize": { "end": 1 }, default null, not { "end": -1 }:
                ".end: expected a whole number of at least 0, found -1";
            "hidden": true, default false, not 1: "invalid type: integer `1`, expected a boolean";
        },
    }
}
