use super::Drawable;
use crate::primitives::{
    FlexDirection,
    FlexWrap,
};

/// Capability for configuring flex container behavior on a node.
pub trait FlexContainer: Drawable {
    /// Reverses or restores the current flex direction based on the provided
    /// flag.
    fn reversed(mut self, reverse: bool) -> Self {
        self.style_mut().set_reversed(reverse);
        self
    }

    /// Sets how flex items wrap within the container.
    fn flex_wrap(mut self, value: FlexWrap) -> Self {
        self.style_mut().flex_wrap = value;
        self
    }

    /// Toggles the current flex direction between normal and reversed.
    ///
    /// This is a convenience method that flips the direction without requiring
    /// an explicit flag.
    fn reverse(self) -> Self {
        let is_reversed = matches!(
            self.style().flex_direction,
            FlexDirection::RowReverse | FlexDirection::ColumnReverse
        );
        self.reversed(!is_reversed)
    }
}
