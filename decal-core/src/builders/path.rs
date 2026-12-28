use super::NodeData;
use crate::{
    capabilities::*,
    layout::{
        Node,
        NodeKind,
        PathMeta,
    },
    macros::impl_sealed,
    primitives::{
        FillRule,
        Paint,
        PathData,
        StrokeCap,
        StrokeJoin,
    },
};

/// Path node.
#[derive(Debug, Clone, Default)]
pub struct Path {
    meta: PathMeta,
    data: NodeData,
}

impl_sealed!(Path);

impl Drawable for Path {
    fn finish(self) -> Node {
        Node::new(NodeKind::Path(Box::new(self.meta)), self.data)
    }
}

impl Path {
    /// Creates a new path node from its geometry.
    pub fn new(data: PathData) -> Self {
        Self {
            meta: PathMeta::new(data),
            data: NodeData::default(),
        }
    }

    /// Sets the paint filling the inside of the path.
    pub fn fill<T>(mut self, value: T) -> Self
    where
        T: Into<Paint>,
    {
        let fill = value.into();
        self.add_resources(fill.clone());
        self.meta.fill = fill;
        self
    }

    /// Sets the rule deciding which parts of the path are filled.
    pub fn fill_rule(mut self, value: FillRule) -> Self {
        self.meta.fill_rule = value;
        self
    }

    /// Sets the paint of the stroke along the path.
    pub fn stroke<T>(mut self, value: T) -> Self
    where
        T: Into<Paint>,
    {
        let stroke = value.into();
        self.add_resources(stroke.clone());
        self.meta.stroke = stroke;
        self
    }

    /// Sets the width of the stroke.
    ///
    /// The stroke is centered on the path and never affects layout. Defaults
    /// to `1.0`.
    pub fn stroke_width(mut self, value: f32) -> Self {
        self.meta.stroke_width = value.max(0.0);
        self
    }

    /// Sets the shape at the ends of open subpaths.
    pub fn stroke_cap(mut self, value: StrokeCap) -> Self {
        self.meta.stroke_cap = value;
        self
    }

    /// Sets the shape at the corners of the path.
    pub fn stroke_join(mut self, value: StrokeJoin) -> Self {
        self.meta.stroke_join = value;
        self
    }
}

impl Dimensions for Path {}
impl Margin for Path {}
impl Opacity for Path {}
impl Positioning for Path {}
impl Transformation for Path {}
impl SelfAlignment for Path {}
impl Visibility for Path {}
impl FilterEffects for Path {}
impl Blending for Path {}
