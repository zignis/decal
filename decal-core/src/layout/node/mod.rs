#[cfg(feature = "serde")]
mod json;

#[cfg(feature = "serde")]
pub(crate) use json::*;

use crate::{
    builders::NodeData,
    layout::{
        Appearance,
        ImageMeta,
        LayoutStyle,
        PathMeta,
        TextMeta,
        Typography,
    },
    primitives::{
        Display,
        Overflow,
    },
    svg::Resource,
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NodeKind {
    Block,
    Flex,
    Column,
    Row,
    #[cfg(feature = "grid")]
    Grid,
    Text(Box<TextMeta>),
    Image(ImageMeta),
    Path(Box<PathMeta>),
}

impl NodeKind {
    pub(crate) fn is_atomic(&self) -> bool {
        matches!(
            self,
            NodeKind::Text(_) | NodeKind::Image(_) | NodeKind::Path(_)
        )
    }
}

/// The single node in the scene graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub(crate) kind: NodeKind,
    pub(crate) style: LayoutStyle,
    pub(crate) visual: Appearance,
    pub(crate) children: Vec<usize>,
    pub(crate) resources: Vec<Resource>,
    pub(crate) typography: Typography,
}

impl Node {
    /// Creates a new [`Node`] from the builder state.
    pub(crate) fn new(kind: NodeKind, data: NodeData) -> Self {
        let mut style = data.style;

        if data.hidden {
            style.display = Display::None;
        }

        Self {
            kind,
            style,
            visual: data.visual,
            children: Vec::new(),
            resources: data.resources,
            typography: data.typography,
        }
    }

    /// Fills the unset typography of the node from the typography of its
    /// parent.
    pub(crate) fn inherit(&mut self, parent: &Typography) {
        self.typography.cascade_from(parent);

        if let NodeKind::Text(meta) = &mut self.kind {
            meta.inherit(&self.typography);
        }
    }

    /// Returns `true` if the node and its subtree are emitted.
    pub(crate) fn is_painted(&self) -> bool {
        self.visual.visible && self.style.display != Display::None
    }

    /// Returns `true` if the node and its subtree can be seen.
    pub(crate) fn is_drawn(&self) -> bool {
        self.is_painted() && self.visual.opacity.get() > 0.0
    }

    /// Returns the position of a child among the children of the node.
    pub(crate) fn child_index(&self, id: usize) -> Option<usize> {
        self.children.iter().position(|&child| child == id)
    }

    /// Returns `true` if any corner radius is non-zero.
    pub(crate) fn has_radius(&self) -> bool {
        let radius = self.visual.corner_radius;
        !radius.top_left.is_zero()
            || !radius.top_right.is_zero()
            || !radius.bottom_left.is_zero()
            || !radius.bottom_right.is_zero()
    }

    /// Determines whether clipping should be applied on each axis.
    pub(crate) fn should_clip(&self) -> (bool, bool) {
        let clip_x = self.style.overflow.x == Overflow::Hidden;
        let clip_y = self.style.overflow.y == Overflow::Hidden;
        (clip_x, clip_y)
    }

    /// Returns `true` if the overflow of the node is clipped on any axis.
    pub(crate) fn is_clipped(&self) -> bool {
        let (clip_x, clip_y) = self.should_clip();
        clip_x || clip_y
    }
}
