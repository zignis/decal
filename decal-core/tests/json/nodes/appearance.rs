use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Background::background: Block::new().background(rgb(0xff0000)),
            { "type": "block", "background": "red" }
            => { "type": "block", "background": "#ff0000" };
        Background::background: Block::new().background([rgb(0xff0000), rgb(0x0000ff)]),
            { "type": "block", "background": ["#ff0000", "#0000ff"] };
        Background::bg: Block::new().bg(rgb(0xff0000)),
            { "type": "block", "bg": "#ff0000" }
            => { "type": "block", "background": "#ff0000" };
        Opacity::opacity: Block::new().opacity(0.5), { "type": "block", "opacity": 0.5 };
        Blending::blend_mode: Block::new().blend_mode(BlendMode::Multiply),
            { "type": "block", "blend_mode": "multiply" };
        Transformation::transform: Block::new().transform(Transform::new().rotate(45.0)),
            { "type": "block", "transform": { "rotate": 45 } };
        Transformation::transform:
            Block::new().transform(Transform::new().rotate(45.0).translate((4.0, 8.0))),
            { "type": "block", "transform": [{ "rotate": 45 }, { "translate": [4, 8] }] };
        FilterEffects::fx: Block::new().fx(Filter::blur(4.0)),
            { "type": "block", "fx": { "blur": 4 } };
        FilterEffects::fx: Block::new().fx([Filter::blur(4.0), Filter::sepia(1.0)]),
            { "type": "block", "fx": [{ "blur": 4 }, { "sepia": 1 }] };
        FilterEffects::backdrop_fx: Block::new().backdrop_fx(Filter::blur(4.0)),
            { "type": "block", "backdrop_fx": { "blur": 4 } };
    })
}
