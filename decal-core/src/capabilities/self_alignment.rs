use super::Drawable;
#[cfg(feature = "grid")]
use crate::primitives::JustifySelf;
use crate::primitives::{
    AlignSelf,
    IntoOptionalLength,
    Length,
};
#[cfg(feature = "grid")]
use taffy::Line;
#[cfg(feature = "grid")]
use taffy::style::GridPlacement;

/// Capability for configuring self-alignment and flex item properties on a
/// node.
pub trait SelfAlignment: Drawable {
    /// Sets how the node is aligned along the cross axis within its container.
    fn align_self<T>(mut self, value: T) -> Self
    where
        T: Into<Option<AlignSelf>>,
    {
        self.style_mut().align_self = value.into();
        self
    }

    /// Sets the initial main size of the node before flexing is applied.
    fn flex_basis<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength,
    {
        self.style_mut().flex_basis = value.into_optional_length().unwrap_or(Length::auto());
        self
    }

    /// Sets the flex grow factor of the node. Nodes with larger factors take a
    /// larger share of the free space.
    fn flex_grow<T>(mut self, value: T) -> Self
    where
        T: Into<Option<f32>>,
    {
        self.style_mut().flex_grow = value.into().unwrap_or(0.0);
        self
    }

    /// Sets the flex shrink factor of the node.
    fn flex_shrink<T>(mut self, value: T) -> Self
    where
        T: Into<Option<f32>>,
    {
        self.style_mut().flex_shrink = value.into().unwrap_or(1.0);
        self
    }

    /// Sets how the node is aligned along the main axis within its container.
    #[cfg(feature = "grid")]
    fn justify_self<T>(mut self, value: T) -> Self
    where
        T: Into<Option<JustifySelf>>,
    {
        self.style_mut().justify_self = value.into();
        self
    }

    /// Sets the grid row lines where the item should start and end.
    #[cfg(feature = "grid")]
    fn grid_row(mut self, value: Line<GridPlacement<String>>) -> Self {
        self.style_mut().grid_row = value.map(non_empty_span);
        self
    }

    /// Sets the grid column lines where the item should start and end.
    #[cfg(feature = "grid")]
    fn grid_column(mut self, value: Line<GridPlacement<String>>) -> Self {
        self.style_mut().grid_column = value.map(non_empty_span);
        self
    }
}

/// Replaces a span of zero tracks that taffy cannot place.
#[cfg(feature = "grid")]
fn non_empty_span(placement: GridPlacement<String>) -> GridPlacement<String> {
    match placement {
        GridPlacement::Span(0) => GridPlacement::Span(1),
        placement => placement,
    }
}
