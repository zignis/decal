use crate::{
    capabilities::*,
    layout::{
        Node,
        NodeKind,
        Typography,
    },
    macros::impl_node_builder,
    paint::{
        Appearance,
        Resource,
    },
};
use taffy::prelude::*;

/// Horizontal flex container node.
#[derive(Debug, Default)]
pub struct Row {
    layout: Style,
    visual: Appearance,
    typography: Typography,
    resources: Vec<Resource>,
}

impl_node_builder!(
    Row,
    build(this) {
        Node::new(
            NodeKind::Row,
            this.layout,
            this.visual,
            Some(this.typography),
            this.resources
        )
    }
);

impl Row {
    /// Creates a new [`Row`] node.
    ///
    /// # Returns
    /// - [`Self`]
    pub fn new() -> Self {
        Self {
            layout: Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

impl Hideable for Row {
    fn hidden(mut self, value: bool) -> Self {
        self.layout.display = if value { Display::None } else { Display::Flex };
        self
    }
}

impl FlexContainer for Row {
    fn reversed(mut self, reverse: bool) -> Self {
        self.layout.flex_direction = if reverse {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        };

        self
    }
}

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
