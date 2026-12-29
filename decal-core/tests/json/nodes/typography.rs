use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        TextStyle::color: Row::new().color(rgb(0xff0000)), { "type": "row", "color": "#ff0000" };
        TextStyle::font_family: Row::new().font_family("IBMPlexSans"),
            { "type": "row", "font_family": "IBMPlexSans" };
        TextStyle::font_size: Row::new().font_size(20.0), { "type": "row", "font_size": 20 };
        TextStyle::line_height: Row::new().line_height(1.5), { "type": "row", "line_height": 1.5 };
        TextStyle::font_weight: Row::new().font_weight(FontWeight::Bold),
            { "type": "row", "font_weight": "bold" };
        TextStyle::letter_spacing: Row::new().letter_spacing(0.1),
            { "type": "row", "letter_spacing": 0.1 };
        TextStyle::font_features:
            Row::new().font_features([FontFeature::on(b"ss01"), FontFeature::off(b"calt")]),
            { "type": "row", "font_features": { "calt": 0, "ss01": 1 } };
        TextStyle::font_features: Row::new().font_features([]),
            { "type": "row", "font_features": {} };
        FontFeature::new:
            Row::new().font_features([FontFeature::on(b"cv01"), FontFeature::new(b"cv01", 3)]),
            { "type": "row", "font_features": { "cv01": 3 } };
        FontFeature::on: Row::new().font_features([FontFeature::on(b"zero")]),
            { "type": "row", "font_features": { "zero": 1 } };
        FontFeature::off: Row::new().font_features([FontFeature::off(b"liga")]),
            { "type": "row", "font_features": { "liga": 0 } };
        TextStyle::tab_size: Row::new().tab_size(4), { "type": "row", "tab_size": 4 };
        TextStyle::font_style: Row::new().font_style(FontStyle::Italic),
            { "type": "row", "font_style": "italic" };
        TextStyle::text_align: Row::new().text_align(TextAlign::Center),
            { "type": "row", "text_align": "center" };
        TextStyle::text_wrap: Row::new().text_wrap(TextWrap::Glyph),
            { "type": "row", "text_wrap": "glyph" };
        TextStyle::ellipsize: Row::new().ellipsize(Ellipsize::End(1)),
            { "type": "row", "ellipsize": { "end": 1 } };
    })
}

#[test]
fn invalid_tags() {
    let node = Row::new().font_features([FontFeature::on(&[0; 4])]);
    let error = serde_json::to_string(&Scene::new(node.finish())).unwrap_err();
    assert_eq!(
        error.to_string(),
        "JSON cannot have the font feature [0, 0, 0, 0]"
    );
}
