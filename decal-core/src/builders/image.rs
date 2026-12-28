use super::NodeData;
use crate::{
    capabilities::*,
    layout::{
        ImageMeta,
        ImageSource,
        LayoutStyle,
        Node,
        NodeKind,
    },
    macros::impl_sealed,
    primitives::{
        CrossOrigin,
        Size,
    },
};

/// Image node.
#[derive(Debug, Clone, Default)]
pub struct Image {
    meta: ImageMeta,
    data: NodeData,
}

impl_sealed!(Image);

impl Drawable for Image {
    fn finish(self) -> Node {
        Node::new(NodeKind::Image(self.meta), self.data)
    }
}

impl Image {
    /// Creates a new image node with a fixed intrinsic size.
    ///
    /// `width` and `height` are the intrinsic size of the image.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let width: f32 = 64.0;
    /// let height: f32 = 64.0;
    /// let scene = decal! {
    ///     Column {
    ///         Image("<image-href>", width, height)
    ///         Image(ImageSource::svg("<markup>"), width, height)
    ///     }
    /// };
    /// ```
    pub fn new<S>(source: S, width: f32, height: f32) -> Self
    where
        S: Into<ImageSource>,
    {
        Self {
            meta: ImageMeta::new(source, width, height),
            data: NodeData::with_style(LayoutStyle {
                size: Size::from_values(width.into(), height.into()),
                ..Default::default()
            }),
        }
    }

    /// Sets the cross-origin policy used when loading the image.
    pub fn cross_origin<T>(mut self, cross_origin: T) -> Self
    where
        T: Into<Option<CrossOrigin>>,
    {
        self.meta.cross_origin = cross_origin.into();
        self
    }
}

impl AspectRatio for Image {}
impl Background for Image {}
impl Border for Image {}
impl RoundedCorners for Image {}
impl Dimensions for Image {}
impl Margin for Image {}
impl Opacity for Image {}
impl Positioning for Image {}
impl Transformation for Image {}
impl SelfAlignment for Image {}
impl Visibility for Image {}
impl FilterEffects for Image {}
impl Blending for Image {}
