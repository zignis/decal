use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    [layouts(), alignments()].into_iter().flatten().collect()
}

fn layouts() -> Vec<Case> {
    cases!(node {
        Display::Block: Block::new().display(Display::Block),
            { "type": "block", "display": "block" } => { "type": "block" };
        Display::Flex: Block::new().display(Display::Flex), { "type": "block", "display": "flex" };
        Display::None: Block::new().display(Display::None),
            { "type": "block", "display": "none" } => { "type": "block", "hidden": true };

        FlexDirection::Row: Flex::new(FlexDirection::Row),
            { "type": "flex", "flex_direction": "row" } => { "type": "flex" };
        FlexDirection::Column: Flex::new(FlexDirection::Column),
            { "type": "flex", "flex_direction": "column" };
        FlexDirection::RowReverse: Flex::new(FlexDirection::RowReverse),
            { "type": "flex", "flex_direction": "row_reverse" };
        FlexDirection::ColumnReverse: Flex::new(FlexDirection::ColumnReverse),
            { "type": "flex", "flex_direction": "column_reverse" };

        FlexWrap::NoWrap: Row::new().flex_wrap(FlexWrap::NoWrap),
            { "type": "row", "flex_wrap": "no_wrap" } => { "type": "row" };
        FlexWrap::Wrap: Row::new().flex_wrap(FlexWrap::Wrap),
            { "type": "row", "flex_wrap": "wrap" };
        FlexWrap::WrapReverse: Row::new().flex_wrap(FlexWrap::WrapReverse),
            { "type": "row", "flex_wrap": "wrap_reverse" };

        Overflow::Visible: Block::new().overflow(Overflow::Visible),
            { "type": "block", "overflow": "visible" } => { "type": "block" };
        Overflow::Hidden: Block::new().overflow(Overflow::Hidden),
            { "type": "block", "overflow": "hidden" };

        Position::Relative: Block::new().position(Position::Relative),
            { "type": "block", "position": "relative" } => { "type": "block" };
        Position::Absolute: Block::new().position(Position::Absolute),
            { "type": "block", "position": "absolute" };
    })
}

fn alignments() -> Vec<Case> {
    cases!(node {
        AlignItems::Start: Row::new().align_items(AlignItems::Start),
            { "type": "row", "align_items": "start" };
        AlignItems::End: Row::new().align_items(AlignItems::End),
            { "type": "row", "align_items": "end" };
        AlignItems::FlexStart: Row::new().align_items(AlignItems::FlexStart),
            { "type": "row", "align_items": "flex_start" };
        AlignItems::FlexEnd: Row::new().align_items(AlignItems::FlexEnd),
            { "type": "row", "align_items": "flex_end" };
        AlignItems::Center: Row::new().align_items(AlignItems::Center),
            { "type": "row", "align_items": "center" };
        AlignItems::Baseline: Row::new().align_items(AlignItems::Baseline),
            { "type": "row", "align_items": "baseline" };
        AlignItems::Stretch: Row::new().align_items(AlignItems::Stretch),
            { "type": "row", "align_items": "stretch" };

        AlignContent::Start: Row::new().align_content(AlignContent::Start),
            { "type": "row", "align_content": "start" };
        AlignContent::End: Row::new().align_content(AlignContent::End),
            { "type": "row", "align_content": "end" };
        AlignContent::FlexStart: Row::new().align_content(AlignContent::FlexStart),
            { "type": "row", "align_content": "flex_start" };
        AlignContent::FlexEnd: Row::new().align_content(AlignContent::FlexEnd),
            { "type": "row", "align_content": "flex_end" };
        AlignContent::Center: Row::new().align_content(AlignContent::Center),
            { "type": "row", "align_content": "center" };
        AlignContent::Stretch: Row::new().align_content(AlignContent::Stretch),
            { "type": "row", "align_content": "stretch" };
        AlignContent::SpaceBetween: Row::new().align_content(AlignContent::SpaceBetween),
            { "type": "row", "align_content": "space_between" };
        AlignContent::SpaceEvenly: Row::new().align_content(AlignContent::SpaceEvenly),
            { "type": "row", "align_content": "space_evenly" };
        AlignContent::SpaceAround: Row::new().align_content(AlignContent::SpaceAround),
            { "type": "row", "align_content": "space_around" };
    })
}
