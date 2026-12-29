use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Dimensions::size: Block::new().size((10, 20)),
            { "type": "block", "size": [10, 20] }
            => { "type": "block", "width": 10, "height": 20 };
        Dimensions::size: Block::new().size(10),
            { "type": "block", "size": 10 }
            => { "type": "block", "width": 10, "height": 10 };
        Dimensions::min_size: Block::new().min_size((10, 20)),
            { "type": "block", "min_size": [10, 20] }
            => { "type": "block", "min_width": 10, "min_height": 20 };
        Dimensions::max_size: Block::new().max_size((10, 20)),
            { "type": "block", "max_size": [10, 20] }
            => { "type": "block", "max_width": 10, "max_height": 20 };
        Dimensions::width: Block::new().width(10), { "type": "block", "width": 10 };
        Dimensions::height: Block::new().height(10), { "type": "block", "height": 10 };
        Dimensions::min_width: Block::new().min_width(10), { "type": "block", "min_width": 10 };
        Dimensions::min_height: Block::new().min_height(10), { "type": "block", "min_height": 10 };
        Dimensions::max_width: Block::new().max_width(10), { "type": "block", "max_width": 10 };
        Dimensions::max_height: Block::new().max_height(10), { "type": "block", "max_height": 10 };
        AspectRatio::aspect_ratio: Block::new().aspect_ratio(1.25),
            { "type": "block", "aspect_ratio": 1.25 };
        AspectRatio::SQUARE: Block::new().aspect_ratio(Block::SQUARE),
            { "type": "block", "aspect_ratio": "square" } => { "type": "block", "aspect_ratio": 1 };
        AspectRatio::THREE_TWO: Block::new().aspect_ratio(Block::THREE_TWO),
            { "type": "block", "aspect_ratio": "three_two" }
            => { "type": "block", "aspect_ratio": 1.5 };
        AspectRatio::FOUR_THREE: Block::new().aspect_ratio(Block::FOUR_THREE),
            { "type": "block", "aspect_ratio": "four_three" }
            => { "type": "block", "aspect_ratio": 1.3333334 };
        AspectRatio::SIXTEEN_NINE: Block::new().aspect_ratio(Block::SIXTEEN_NINE),
            { "type": "block", "aspect_ratio": "sixteen_nine" }
            => { "type": "block", "aspect_ratio": 1.7777778 };
        AspectRatio::NINE_SIXTEEN: Block::new().aspect_ratio(Block::NINE_SIXTEEN),
            { "type": "block", "aspect_ratio": "nine_sixteen" }
            => { "type": "block", "aspect_ratio": 0.5625 };
        AspectRatio::aspect_square: Block::new().aspect_square(),
            { "type": "block", "aspect_ratio": "square" }
            => { "type": "block", "aspect_ratio": 1 };
        AspectRatio::aspect_three_two: Block::new().aspect_three_two(),
            { "type": "block", "aspect_ratio": "three_two" }
            => { "type": "block", "aspect_ratio": 1.5 };
        AspectRatio::aspect_four_three: Block::new().aspect_four_three(),
            { "type": "block", "aspect_ratio": "four_three" }
            => { "type": "block", "aspect_ratio": 1.3333334 };
        AspectRatio::aspect_sixteen_nine: Block::new().aspect_sixteen_nine(),
            { "type": "block", "aspect_ratio": "sixteen_nine" }
            => { "type": "block", "aspect_ratio": 1.7777778 };
        AspectRatio::aspect_nine_sixteen: Block::new().aspect_nine_sixteen(),
            { "type": "block", "aspect_ratio": "nine_sixteen" }
            => { "type": "block", "aspect_ratio": 0.5625 };
    })
}
