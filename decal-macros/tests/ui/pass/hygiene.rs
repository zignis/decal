use ::decal::prelude::*;

mod decal {}

#[allow(dead_code)]
struct Vec;

struct Size;

impl Size {
    const SMALL: f32 = 5.0;
}

fn main() {
    // names from the prelude
    let zero = 1.0;
    let rgb = 2.0;
    // names of the generated variables
    let main_scene = 3.0;
    let row_node_1 = 4.0;
    let text_spans = "DECAL";

    let _ = decal! {
        Row {
            Block {}.size(zero + rgb + main_scene + row_node_1)
            Text(text!(text_spans))
        }
          .size(Size::SMALL)
    };
}
