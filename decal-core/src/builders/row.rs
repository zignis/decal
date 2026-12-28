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

/// Horizontal flex container node.
#[derive(Debug, Clone)]
pub struct Row {
    data: NodeData,
}

impl_sealed!(Row);

impl Drawable for Row {
    fn finish(self) -> Node {
        Node::new(NodeKind::Row, self.data)
    }
}

impl Default for Row {
    fn default() -> Self {
        Self::new()
    }
}

impl Row {
    /// Creates a new [`Row`] node.
    pub fn new() -> Self {
        Self {
            data: NodeData::with_style(LayoutStyle {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                ..Default::default()
            }),
        }
    }
}

impl FlexContainer for Row {}

impl AspectRatio for Row {}
impl Background for Row {}
impl Border for Row {}
impl RoundedCorners for Row {}
impl Dimensions for Row {}
impl Gap for Row {}
impl ContainerAlignment for Row {}
impl Margin for Row {}
impl Padding for Row {}
impl Clipping for Row {}
impl Opacity for Row {}
impl Positioning for Row {}
impl Transformation for Row {}
impl TextStyle for Row {}
impl SelfAlignment for Row {}
impl Visibility for Row {}
impl FilterEffects for Row {}
impl Blending for Row {}
