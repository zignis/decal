use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Border::border_width: Block::new().border_width((1, 2, 3, 4)),
            { "type": "block", "border_width": [1, 2, 3, 4] };
        Border::border_x_width: Block::new().border_x_width((3, 4)),
            { "type": "block", "border_x_width": [3, 4] }
            => { "type": "block", "border_width": [0, 4, 0, 3] };
        Border::border_y_width: Block::new().border_y_width((3, 4)),
            { "type": "block", "border_y_width": [3, 4] }
            => { "type": "block", "border_width": [3, 0, 4] };
        Border::border_top_width: Block::new().border_top_width(4),
            { "type": "block", "border_top_width": 4 }
            => { "type": "block", "border_width": [4, 0, 0] };
        Border::border_right_width: Block::new().border_right_width(4),
            { "type": "block", "border_right_width": 4 }
            => { "type": "block", "border_width": [0, 4, 0, 0] };
        Border::border_bottom_width: Block::new().border_bottom_width(4),
            { "type": "block", "border_bottom_width": 4 }
            => { "type": "block", "border_width": [0, 0, 4] };
        Border::border_left_width: Block::new().border_left_width(4),
            { "type": "block", "border_left_width": 4 }
            => { "type": "block", "border_width": [0, 0, 0, 4] };
        Border::border: Block::new().border(rgb(0xff0000)),
            { "type": "block", "border": "#ff0000" };
        Border::border: Block::new().border([rgb(0xff0000), rgb(0x0000ff)]),
            { "type": "block", "border": ["#ff0000", "#0000ff"] };
        Border::border_style: Block::new().border_style(BorderStyle::Dotted),
            { "type": "block", "border_style": "dotted" };

        RoundedCorners::corner_radius: Block::new().corner_radius(4),
            { "type": "block", "corner_radius": 4 };
        RoundedCorners::corner_radius: Block::new().corner_radius((1, 2, 3, 4)),
            { "type": "block", "corner_radius": [1, 2, 3, 4] };
        RoundedCorners::corner_top_left_radius: Block::new().corner_top_left_radius(4),
            { "type": "block", "corner_top_left_radius": 4 }
            => { "type": "block", "corner_radius": [4, 0, 0] };
        RoundedCorners::corner_top_right_radius: Block::new().corner_top_right_radius(4),
            { "type": "block", "corner_top_right_radius": 4 }
            => { "type": "block", "corner_radius": [0, 4, 0, 0] };
        RoundedCorners::corner_bottom_right_radius: Block::new().corner_bottom_right_radius(4),
            { "type": "block", "corner_bottom_right_radius": 4 }
            => { "type": "block", "corner_radius": [0, 0, 4] };
        RoundedCorners::corner_bottom_left_radius: Block::new().corner_bottom_left_radius(4),
            { "type": "block", "corner_bottom_left_radius": 4 }
            => { "type": "block", "corner_radius": [0, 0, 0, 4] };
    })
}
