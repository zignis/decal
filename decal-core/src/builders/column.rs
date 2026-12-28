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

/// Vertical flex container node.
#[derive(Debug, Clone)]
pub struct Column {
    data: NodeData,
}

impl_sealed!(Column);

impl Drawable for Column {
    fn finish(self) -> Node {
        Node::new(NodeKind::Column, self.data)
    }
}

impl Default for Column {
    fn default() -> Self {
        Self::new()
    }
}

impl Column {
    /// Creates a new [`Column`] node.
    pub fn new() -> Self {
        Self {
            data: NodeData::with_style(LayoutStyle {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            }),
        }
    }
}

impl FlexContainer for Column {}

impl AspectRatio for Column {}
impl Background for Column {}
impl Border for Column {}
impl RoundedCorners for Column {}
impl Dimensions for Column {}
impl Gap for Column {}
impl ContainerAlignment for Column {}
impl Margin for Column {}
impl Padding for Column {}
impl Clipping for Column {}
impl Opacity for Column {}
impl Positioning for Column {}
impl Transformation for Column {}
impl TextStyle for Column {}
impl SelfAlignment for Column {}
impl Visibility for Column {}
impl FilterEffects for Column {}
impl Blending for Column {}
