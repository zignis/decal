use super::Drawable;
use crate::{
    attributes::IntoPair,
    primitives::{
        LengthPercentage,
        Size,
    },
};

/// Capability for configuring gaps between child elements of a container.
pub trait Gap: Drawable {
    /// Sets the gap between child elements as a single value for both axes, or
    /// a `(horizontal, vertical)` pair.
    fn gap<T>(mut self, value: T) -> Self
    where
        T: IntoPair<LengthPercentage>,
    {
        let (width, height) = value.into_pair().unwrap_or_default();
        self.style_mut().gap = Size { width, height };
        self
    }
}
