use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

/// A span of a text node.
mod span {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(span: TextSpan) -> Scene {
        Scene::new(Text::new(vec![span]).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "text", "content": json })
    }
}

pub fn cases() -> Vec<Case> {
    [texts(), spans()].into_iter().flatten().collect()
}

fn texts() -> Vec<Case> {
    cases!(node {
        Text::new: Text::new("decal"), { "type": "text", "content": "decal" };
        Text::new:
            Text::new(vec![TextSpan::new("a".to_string()), TextSpan::new("b".to_string())]),
            { "type": "text", "content": ["a", "b"] };
        Text::stencil: Text::new("a").stencil(rgb(0xff0000)),
            { "type": "text", "content": "a", "stencil": "#ff0000" };
        Text::stencil: Text::new("a").stencil([rgb(0xff0000), rgb(0x0000ff)]),
            { "type": "text", "content": "a", "stencil": ["#ff0000", "#0000ff"] };
        Text::stencil_scope: Text::new("a").stencil_scope(StencilScope::VectorGlyphs),
            { "type": "text", "content": "a", "stencil_scope": "vector_glyphs" };
        Text::stencil_type: Text::new("a").stencil_type(StencilType::Luminance),
            { "type": "text", "content": "a", "stencil_type": "luminance" };
    })
}

fn spans() -> Vec<Case> {
    cases!(span {
        TextSpan::new: TextSpan::new("a".to_string()), "a";
        TextSpan::new: TextSpan::new("a".to_string()), { "content": "a" } => "a";
        TextSpan::family: TextSpan::new("a".to_string()).family("IBMPlexSans".to_string()),
            { "content": "a", "family": "IBMPlexSans" };
        TextSpan::size: TextSpan::new("a".to_string()).size(20.0),
            { "content": "a", "size": 20 };
        TextSpan::line_height: TextSpan::new("a".to_string()).line_height(1.5),
            { "content": "a", "line_height": 1.5 };
        TextSpan::weight: TextSpan::new("a".to_string()).weight(FontWeight::Bold),
            { "content": "a", "weight": "bold" };
        TextSpan::color: TextSpan::new("a".to_string()).color(Paint::from(rgb(0xff0000))),
            { "content": "a", "color": "#ff0000" };
        TextSpan::style: TextSpan::new("a".to_string()).style(FontStyle::Italic),
            { "content": "a", "style": "italic" };
        TextSpan::letter_spacing: TextSpan::new("a".to_string()).letter_spacing(0.1),
            { "content": "a", "letter_spacing": 0.1 };
        TextSpan::features: TextSpan::new("a".to_string()).features([FontFeature::on(b"ss01")]),
            { "content": "a", "features": { "ss01": 1 } };
        TextSpan::ellipsize: TextSpan::new("a".to_string()).ellipsize(Ellipsize::End(2)),
            { "content": "a", "ellipsize": { "end": 2 } };
        TextSpan::hidden: TextSpan::new("a".to_string()).hidden(true),
            { "content": "a", "hidden": true };
    })
}
