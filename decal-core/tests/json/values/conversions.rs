use crate::{
    case::Case,
    nodes::node,
    paints::paint,
    transforms::transform,
};
use decal::prelude::*;

/// The traits that convert the arg of a method.
pub fn cases() -> Vec<Case> {
    let nodes = cases!(node {
        IntoCornerRadius::into_corner_radius:
            Block::new().corner_radius((1, 2).into_corner_radius()),
            { "type": "block", "corner_radius": [1, 2] };
        IntoDimensions::into_dimensions: Block::new().size((1, 2).into_dimensions()),
            { "type": "block", "size": [1, 2] } => { "type": "block", "width": 1, "height": 2 };
        IntoEdges::into_edges: Block::new().margin(IntoEdges::<Length>::into_edges((1, 2, 3))),
            { "type": "block", "margin": [1, 2, 3] };
        IntoPair::into_pair:
            Block::new().gap(IntoPair::<LengthPercentage>::into_pair((1, 2)).unwrap()),
            { "type": "block", "gap": [1, 2] };
        IntoOverflow::into_overflow: Block::new().overflow(Overflow::Hidden.into_overflow()),
            { "type": "block", "overflow": "hidden" };
        IntoOptionalLength::into_optional_length:
            Block::new().width(IntoOptionalLength::<Length>::into_optional_length(4)),
            { "type": "block", "width": 4 };
        IntoText::into_text_spans: Text::new("a".into_text_spans()),
            { "type": "text", "content": "a" };
        IntoTextSpan::into_text_span: Text::new(vec!["a".into_text_span()]),
            { "type": "text", "content": "a" };
    });

    let paints = cases!(paint {
        IntoPaintLayer::into_layer: rgb(0xff0000).into_layer(), "#ff0000";
        IntoPaintStack::into_paint_stack:
            [rgb(0xff0000), rgb(0x0000ff)].into_paint_stack(),
            ["#ff0000", "#0000ff"];
        IntoRgb::into_rgb: 0xff0000.into_rgb(), "#ff0000";
        IntoRgba::into_rgba: 0xff000080.into_rgba(), "#ff000080";
    });

    let transforms = cases!(transform {
        IntoFloatPair::into_float_pair: Transform::new().translate(4.0.into_float_pair()),
            { "translate": 4 };
    });

    nodes.into_iter().chain(paints).chain(transforms).collect()
}
