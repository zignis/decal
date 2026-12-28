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

/// Flex container node.
#[derive(Debug, Clone, Default)]
pub struct Flex {
    data: NodeData,
}

impl_sealed!(Flex);

impl Drawable for Flex {
    fn finish(self) -> Node {
        Node::new(NodeKind::Flex, self.data)
    }
}

impl Flex {
    /// Creates a new [`Flex`] node.
    pub fn new(direction: FlexDirection) -> Self {
        Self {
            data: NodeData::with_style(LayoutStyle {
                display: Display::Flex,
                flex_direction: direction,
                ..Default::default()
            }),
        }
    }
}

impl AspectRatio for Flex {}
impl Background for Flex {}
impl Border for Flex {}
impl RoundedCorners for Flex {}
impl Dimensions for Flex {}
impl Gap for Flex {}
impl FlexContainer for Flex {}
impl ContainerAlignment for Flex {}
impl Margin for Flex {}
impl Padding for Flex {}
impl Clipping for Flex {}
impl Opacity for Flex {}
impl Positioning for Flex {}
impl Transformation for Flex {}
impl TextStyle for Flex {}
impl SelfAlignment for Flex {}
impl Visibility for Flex {}
impl FilterEffects for Flex {}
impl Blending for Flex {}
