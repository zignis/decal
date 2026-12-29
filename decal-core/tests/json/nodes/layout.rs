use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Positioning::position: Block::new().position(Position::Absolute),
            { "type": "block", "position": "absolute" };
        Clipping::overflow: Block::new().overflow(Overflow::Hidden),
            { "type": "block", "overflow": "hidden" };
        Clipping::overflow: Block::new().overflow((Overflow::Hidden, Overflow::Visible)),
            { "type": "block", "overflow": ["hidden", "visible"] };
        Clipping::overflow_x: Block::new().overflow_x(Overflow::Hidden),
            { "type": "block", "overflow_x": "hidden" }
            => { "type": "block", "overflow": ["hidden", "visible"] };
        Clipping::overflow_y: Block::new().overflow_y(Overflow::Hidden),
            { "type": "block", "overflow_y": "hidden" }
            => { "type": "block", "overflow": ["visible", "hidden"] };
        Clipping::overflow_hidden: Block::new().overflow_hidden(),
            { "type": "block", "overflow": "hidden" };
        Clipping::overflow_visible: Block::new().overflow_visible(),
            { "type": "block", "overflow": "visible" } => { "type": "block" };
        Gap::gap: Row::new().gap(4), { "type": "row", "gap": 4 };
        Gap::gap: Row::new().gap((4, 8)), { "type": "row", "gap": [4, 8] };
        ContainerAlignment::align_items: Row::new().align_items(AlignItems::Center),
            { "type": "row", "align_items": "center" };
        ContainerAlignment::align_content: Row::new().align_content(AlignContent::End),
            { "type": "row", "align_content": "end" };
        ContainerAlignment::justify_content:
            Row::new().justify_content(JustifyContent::SpaceBetween),
            { "type": "row", "justify_content": "space_between" };
        FlexContainer::flex_wrap: Row::new().flex_wrap(FlexWrap::Wrap),
            { "type": "row", "flex_wrap": "wrap" };
        FlexContainer::reversed: Row::new().reversed(true), { "type": "row", "reversed": true };
        FlexContainer::reversed: Row::new().reversed(false),
            { "type": "row", "reversed": false } => { "type": "row" };
        FlexContainer::reversed: Flex::new(FlexDirection::Column).reversed(true),
            { "type": "flex", "flex_direction": "column", "reversed": true }
            => { "type": "flex", "flex_direction": "column_reverse" };
        FlexContainer::reversed: Flex::new(FlexDirection::RowReverse).reversed(false),
            { "type": "flex", "flex_direction": "row_reverse", "reversed": false }
            => { "type": "flex" };
        FlexContainer::reverse: Column::new().reverse(), { "type": "column", "reversed": true };
        FlexContainer::reverse: Block::new().reverse(),
            { "type": "block", "reversed": true }
            => { "type": "block", "flex_direction": "row_reverse" };
        SelfAlignment::align_self: Block::new().align_self(AlignSelf::Center),
            { "type": "block", "align_self": "center" };
        SelfAlignment::flex_basis: Block::new().flex_basis(pct(50)),
            { "type": "block", "flex_basis": "50%" };
        SelfAlignment::flex_grow: Block::new().flex_grow(1.0),
            { "type": "block", "flex_grow": 1 };
        SelfAlignment::flex_shrink: Block::new().flex_shrink(0.5),
            { "type": "block", "flex_shrink": 0.5 };
        Visibility::hidden: Block::new().hidden(true), { "type": "block", "hidden": true };
        Visibility::hidden: Block::new().hidden(false),
            { "type": "block", "hidden": false } => { "type": "block" };
        Visibility::hide: Row::new().hide(), { "type": "row", "hidden": true };
        Visibility::show: Row::new().show(), { "type": "row", "hidden": false } => { "type": "row" };
        Visibility::visible: Block::new().visible(false), { "type": "block", "visible": false };
    })
}
