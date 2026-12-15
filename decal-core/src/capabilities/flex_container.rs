use super::Drawable;
use crate::primitives::FlexWrap;
use taffy::FlexDirection::*;

/// Capability for configuring flex container behavior on a node.
pub trait FlexContainer: Drawable {
    /// Reverses or restores the current flex direction based on the provided
    /// flag.
    fn reversed(mut self, reverse: bool) -> Self {
        let is_row = matches!(self.style().flex_direction, Row | RowReverse);
        self.style_mut().flex_direction = match (is_row, reverse) {
            (true, false) => Row,
            (true, true) => RowReverse,
            (false, false) => Column,
            (false, true) => ColumnReverse,
        };

        self
    }

    /// Sets how flex items wrap within the container.
    fn flex_wrap(mut self, value: FlexWrap) -> Self {
        self.style_mut().flex_wrap = value.into();
        self
    }

    /// Toggles the current flex direction between normal and reversed.
    ///
    /// This is a convenience method that flips the direction without requiring
    /// an explicit flag.
    fn reverse(self) -> Self {
        let is_reversed = matches!(self.style().flex_direction, RowReverse | ColumnReverse);
        self.reversed(!is_reversed)
    }
}
