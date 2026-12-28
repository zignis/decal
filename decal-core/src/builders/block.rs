use super::NodeData;
use crate::{
    capabilities::*,
    layout::{
        LayoutStyle,
        Node,
        NodeKind,
    },
    macros::impl_sealed,
    primitives::{
        Display,
        FlexDirection,
    },
};

/// Block node.
#[derive(Debug, Clone)]
pub struct Block {
    data: NodeData,
}

impl_sealed!(Block);

impl Drawable for Block {
    fn finish(self) -> Node {
        Node::new(NodeKind::Block, self.data)
    }
}

impl Default for Block {
    fn default() -> Self {
        Self::new()
    }
}

impl Block {
    /// Creates a new block node.
    pub fn new() -> Self {
        Self {
            data: NodeData::with_style(LayoutStyle {
                display: taffy::Display::Block,
                ..Default::default()
            }),
        }
    }

    /// Sets the display mode of the block.
    pub fn display(mut self, display: Display) -> Self {
        self.data.style.display = display.into();
        self
    }

    /// Sets the flex direction used when the block is set to [`Display::Flex`].
    pub fn flex_direction(mut self, direction: FlexDirection) -> Self {
        self.data.style.flex_direction = direction.into();
        self
    }

    /// Sets display property of the block to [`Display::Flex`] with direction
    /// set to [`FlexDirection::Column`].
    pub fn flex_col(self) -> Self {
        self.display(Display::Flex)
            .flex_direction(FlexDirection::Column)
    }

    /// Sets display property of the block to [`Display::Flex`] with direction
    /// set to [`FlexDirection::Row`].
    pub fn flex_row(self) -> Self {
        self.display(Display::Flex)
            .flex_direction(FlexDirection::Row)
    }
}

impl AspectRatio for Block {}
impl Background for Block {}
impl Border for Block {}
impl RoundedCorners for Block {}
impl Dimensions for Block {}
impl Gap for Block {}
impl ContainerAlignment for Block {}
impl FlexContainer for Block {}
impl SelfAlignment for Block {}
impl Margin for Block {}
impl Padding for Block {}
impl Clipping for Block {}
impl Opacity for Block {}
impl Visibility for Block {}
impl Positioning for Block {}
impl Transformation for Block {}
impl TextStyle for Block {}
impl FilterEffects for Block {}
impl Blending for Block {}

#[cfg(feature = "grid")]
impl GridContainer for Block {}
