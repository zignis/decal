use crate::primitives::{
    Length,
    LengthPercentage,
};

/// The two-dimensional size expressed as a `width` and `height` pair.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Size<T>
where
    T: Copy,
{
    /// The width value.
    pub width: T,
    /// The height value.
    pub height: T,
}

impl<T> Size<T>
where
    T: Copy,
{
    /// Creates a new [`Size`] instance.
    #[must_use]
    pub const fn from_values(width: T, height: T) -> Self {
        Self { width, height }
    }

    /// Returns the width component of the size.
    pub fn width(&self) -> T {
        self.width
    }

    /// Returns the height component of the size.
    pub fn height(&self) -> T {
        self.height
    }
}

impl<const AUTO: bool, const PERCENT: bool> Default for Size<Length<AUTO, PERCENT>> {
    fn default() -> Self {
        Self::from_values(Length::zero(), Length::zero())
    }
}

impl Size<f32> {
    pub(crate) fn from_taffy(size: taffy::Size<f32>) -> Self {
        Self {
            width: size.width,
            height: size.height,
        }
    }
}

impl Size<Length> {
    pub(crate) fn to_taffy(self) -> taffy::Size<taffy::LengthPercentageAuto> {
        taffy::Size {
            width: self.width.to_taffy(),
            height: self.height.to_taffy(),
        }
    }
}

impl Size<LengthPercentage> {
    pub(crate) fn to_taffy(self) -> taffy::Size<taffy::LengthPercentage> {
        taffy::Size {
            width: self.width.to_taffy(),
            height: self.height.to_taffy(),
        }
    }
}
