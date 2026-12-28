use super::NodeData;
use crate::{
    capabilities::*,
    layout::{
        LayoutStyle,
        Node,
        NodeKind,
    },
    macros::impl_sealed,
    primitives::Display,
};

/// Grid container node.
#[derive(Debug, Clone)]
pub struct Grid {
    data: NodeData,
}

impl_sealed!(Grid);

impl Drawable for Grid {
    fn finish(self) -> Node {
        Node::new(NodeKind::Grid, self.data)
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Grid {
    /// Creates a new [`Grid`] node.
    pub fn new() -> Self {
        Self {
            data: NodeData::with_style(LayoutStyle {
                display: Display::Grid,
                ..Default::default()
            }),
        }
    }
}

impl AspectRatio for Grid {}
impl Background for Grid {}
impl Border for Grid {}
impl RoundedCorners for Grid {}
impl Dimensions for Grid {}
impl Gap for Grid {}
impl ContainerAlignment for Grid {}
impl Margin for Grid {}
impl Padding for Grid {}
impl Clipping for Grid {}
impl Opacity for Grid {}
impl Positioning for Grid {}
impl Transformation for Grid {}
impl TextStyle for Grid {}
impl SelfAlignment for Grid {}
impl Visibility for Grid {}
impl FilterEffects for Grid {}
impl Blending for Grid {}
impl GridContainer for Grid {}
