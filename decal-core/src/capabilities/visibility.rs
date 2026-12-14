use super::Drawable;

/// Capability for controlling the visibility of a node.
pub trait Visibility: Drawable {
    /// Sets whether the node is drawn. An invisible node still takes up space
    /// in the layout.
    fn visible(mut self, value: bool) -> Self {
        self.visual_mut().visible = value;
        self
    }
}
