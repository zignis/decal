use super::Drawable;
use crate::primitives::BlendMode;

/// Capability for configuring blending mode on a node.
pub trait Blending: Drawable {
    /// Sets the blend mode for the node.
    fn blend_mode(mut self, value: BlendMode) -> Self {
        self.visual_mut().blend_mode = value;
        self
    }
}
