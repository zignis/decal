use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Margin::margin: Block::new().margin(4), { "type": "block", "margin": 4 };
        Margin::margin: Block::new().margin((1, 2)), { "type": "block", "margin": [1, 2] };
        Margin::margin: Block::new().margin((1, 2, 3)), { "type": "block", "margin": [1, 2, 3] };
        Margin::margin: Block::new().margin((1, 2, 3, 4)),
            { "type": "block", "margin": [1, 2, 3, 4] };
        Margin::margin: Block::new().margin((1, 2, 3, 2)),
            { "type": "block", "margin": [1, 2, 3, 2] }
            => { "type": "block", "margin": [1, 2, 3] };
        Margin::margin: Block::new().margin(auto::<true>()), { "type": "block", "margin": "auto" };
        Margin::margin_x: Block::new().margin_x(4),
            { "type": "block", "margin_x": 4 } => { "type": "block", "margin": [0, 4] };
        Margin::margin_x: Block::new().margin_x((3, 4)),
            { "type": "block", "margin_x": [3, 4] } => { "type": "block", "margin": [0, 4, 0, 3] };
        Margin::margin_y: Block::new().margin_y((3, 4)),
            { "type": "block", "margin_y": [3, 4] } => { "type": "block", "margin": [3, 0, 4] };
        Margin::margin_top: Block::new().margin_top(4),
            { "type": "block", "margin_top": 4 } => { "type": "block", "margin": [4, 0, 0] };
        Margin::margin_right: Block::new().margin_right(4),
            { "type": "block", "margin_right": 4 } => { "type": "block", "margin": [0, 4, 0, 0] };
        Margin::margin_bottom: Block::new().margin_bottom(4),
            { "type": "block", "margin_bottom": 4 } => { "type": "block", "margin": [0, 0, 4] };
        Margin::margin_left: Block::new().margin_left(4),
            { "type": "block", "margin_left": 4 } => { "type": "block", "margin": [0, 0, 0, 4] };

        Padding::padding: Block::new().padding((1, 2, 3, 4)),
            { "type": "block", "padding": [1, 2, 3, 4] };
        Padding::padding_x: Block::new().padding_x((3, 4)),
            { "type": "block", "padding_x": [3, 4] }
            => { "type": "block", "padding": [0, 4, 0, 3] };
        Padding::padding_y: Block::new().padding_y((3, 4)),
            { "type": "block", "padding_y": [3, 4] } => { "type": "block", "padding": [3, 0, 4] };
        Padding::padding_top: Block::new().padding_top(4),
            { "type": "block", "padding_top": 4 } => { "type": "block", "padding": [4, 0, 0] };
        Padding::padding_right: Block::new().padding_right(4),
            { "type": "block", "padding_right": 4 }
            => { "type": "block", "padding": [0, 4, 0, 0] };
        Padding::padding_bottom: Block::new().padding_bottom(4),
            { "type": "block", "padding_bottom": 4 } => { "type": "block", "padding": [0, 0, 4] };
        Padding::padding_left: Block::new().padding_left(4),
            { "type": "block", "padding_left": 4 } => { "type": "block", "padding": [0, 0, 0, 4] };
    })
}
