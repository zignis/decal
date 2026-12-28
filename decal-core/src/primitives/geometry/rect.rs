use crate::primitives::{
    Length,
    LengthPercentage,
};

/// The rectangle defined by values for each edge.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Rect<T>
where
    T: Copy,
{
    /// The top edge value.
    pub top: T,
    /// The right edge value.
    pub right: T,
    /// The bottom edge value.
    pub bottom: T,
    /// The left edge value.
    pub left: T,
}

impl<T> Rect<T>
where
    T: Copy,
{
    /// Creates a new [`Rect`] instance.
    #[must_use]
    pub const fn from_values(top: T, right: T, bottom: T, left: T) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    /// Returns the rectangle edges as a tuple in `top`, `right`, `bottom`,
    /// `left` order.
    #[must_use]
    pub(crate) const fn tuple(&self) -> (T, T, T, T) {
        (self.top, self.right, self.bottom, self.left)
    }
}

impl<const AUTO: bool, const PERCENT: bool> Default for Rect<Length<AUTO, PERCENT>> {
    fn default() -> Self {
        Self::from_values(
            Length::zero(),
            Length::zero(),
            Length::zero(),
            Length::zero(),
        )
    }
}

impl Rect<LengthPercentage> {
    pub(crate) fn to_taffy(self) -> taffy::Rect<taffy::LengthPercentage> {
        taffy::Rect {
            top: self.top.to_taffy(),
            right: self.right.to_taffy(),
            bottom: self.bottom.to_taffy(),
            left: self.left.to_taffy(),
        }
    }
}

impl Rect<Length> {
    pub(crate) fn to_taffy(self) -> taffy::Rect<taffy::LengthPercentageAuto> {
        taffy::Rect {
            top: self.top.to_taffy(),
            right: self.right.to_taffy(),
            bottom: self.bottom.to_taffy(),
            left: self.left.to_taffy(),
        }
    }
}

impl Rect<f32> {
    pub(crate) fn from_taffy(rect: taffy::Rect<f32>) -> Self {
        Self {
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
            left: rect.left,
        }
    }
}
