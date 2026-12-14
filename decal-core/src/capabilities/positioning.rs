use super::Drawable;
use crate::primitives::Position;

/// Capability for configuring the positioning of a node.
pub trait Positioning: Drawable {
    /// Sets the positioning mode.
    fn position(mut self, value: Position) -> Self {
        self.style_mut().position = value.into();
        self
    }
}
