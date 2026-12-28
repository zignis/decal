use super::Drawable;

/// Capability for hiding a node.
pub trait Visibility: Drawable {
    /// Sets whether the node is drawn. An invisible node still takes up space
    /// in the layout.
    fn visible(mut self, value: bool) -> Self {
        self.visual_mut().visible = value;
        self
    }

    /// Sets whether the node is hidden. A hidden node is removed from the
    /// layout, like [`Display::None`].
    ///
    /// [`Display::None`]: crate::primitives::Display::None
    fn hidden(mut self, value: bool) -> Self {
        self.data_mut().hidden = value;
        self
    }

    /// Hides the node.
    fn hide(self) -> Self {
        self.hidden(true)
    }

    /// Shows the node if it was previously hidden.
    fn show(self) -> Self {
        self.hidden(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        builders::{
            Block,
            Image,
        },
        primitives::Display,
    };

    #[test]
    fn showing_keeps_the_original_display() {
        let node = Block::new().hidden(false).finish();
        assert_eq!(node.style.display, Display::Block);

        let node = Image::new("", 1.0, 1.0).hide().show().finish();
        assert_eq!(node.style.display, Display::Flex);
    }

    #[test]
    fn hiding_twice_then_showing_restores_the_display() {
        let node = Block::new().hide().hide().show().finish();
        assert_eq!(node.style.display, Display::Block);
    }

    #[test]
    fn hidden_nodes_have_no_display() {
        let node = Block::new().flex_row().hide().finish();
        assert_eq!(node.style.display, Display::None);
    }
}
