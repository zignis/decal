use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Block::new: Block::new(), { "type": "block" };
        Block::display: Block::new().display(Display::Flex),
            { "type": "block", "display": "flex" };
        Block::flex_direction: Block::new().flex_direction(FlexDirection::Column),
            { "type": "block", "flex_direction": "column" };
        Block::flex_col: Block::new().flex_col(),
            { "type": "block", "display": "flex", "flex_direction": "column" };
        Block::flex_row: Block::new().flex_row(),
            { "type": "block", "display": "flex", "flex_direction": "row" }
            => { "type": "block", "display": "flex" };
        Flex::new: Flex::new(FlexDirection::Row), { "type": "flex" };
        Flex::new: Flex::new(FlexDirection::Column),
            { "type": "flex", "flex_direction": "column" };
        Column::new: Column::new(), { "type": "column" };
        Row::new: Row::new(), { "type": "row" };
    })
}
