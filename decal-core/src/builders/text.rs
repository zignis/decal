use super::{
    IntoText,
    NodeData,
};
use crate::{
    attributes::IntoPaintStack,
    capabilities::*,
    layout::{
        Node,
        NodeKind,
        StencilScope,
        StencilType,
        TextMeta,
    },
    macros::impl_sealed,
};

/// Text node.
#[derive(Debug, Clone, Default)]
pub struct Text {
    meta: TextMeta,
    data: NodeData,
}

impl_sealed!(Text);

impl Drawable for Text {
    fn finish(self) -> Node {
        let mut meta = self.meta;
        meta.inherit(&self.data.typography);
        Node::new(NodeKind::Text(Box::new(meta)), self.data)
    }
}

impl Text {
    /// Creates a new text node from the provided content.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let scene = decal! {
    ///     Column {
    ///         Text("another example text")
    ///         Text(text! {
    ///             "some ",
    ///             ("example ", { weight: FontWeight::Bold }),
    ///             "text."
    ///         })
    ///     }
    /// };
    /// ```
    ///
    /// See the [`text!`] macro for more advanced span composition examples.
    ///
    /// [`text!`]: decal_macros::text
    pub fn new<S>(content: S) -> Self
    where
        S: IntoText,
    {
        let spans = content.into_text_spans();
        let resources = spans
            .iter()
            .flat_map(|span| span.resources.iter().cloned())
            .collect();

        Self {
            meta: TextMeta::new(spans),
            data: NodeData {
                resources,
                ..Default::default()
            },
        }
    }

    /// Use this text as a stencil mask to the provided source (paint stack).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let gradient =
    ///     LinearGradient::right().stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 255, 0))]);
    ///
    /// let scene = decal! {
    ///     Text("hello")
    ///         .stencil(gradient)
    /// };
    /// ```
    pub fn stencil<T>(mut self, value: T) -> Self
    where
        T: IntoPaintStack,
    {
        let paint = value.into_paint_stack();
        self.meta.stencil_paint(paint.clone());
        self.add_resources(paint);
        self
    }

    /// Sets the scope that determines which glyphs participate in stencil mask
    /// generation.
    ///
    /// # Examples
    ///
    /// Exclude color glyphs such as emojis from the stencil mask while still
    /// rendering them normally.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let gradient =
    ///     LinearGradient::right().stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 255, 0))]);
    ///
    /// let scene = decal! {
    ///     Text("hello 🐠")
    ///         .stencil(gradient)
    ///         .stencil_scope(StencilScope::VectorGlyphs)
    /// };
    /// ```
    ///
    /// Include all glyphs, including color glyphs such as emojis, in the
    /// stencil mask.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let gradient =
    ///     LinearGradient::right().stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 255, 0))]);
    ///
    /// let scene = decal! {
    ///     Text("hello 🐠")
    ///         .stencil(gradient)
    ///         .stencil_scope(StencilScope::AllGlyphs)
    /// };
    /// ```
    pub fn stencil_scope(mut self, scope: StencilScope) -> Self {
        self.meta.stencil_scope(scope);
        self
    }

    /// Sets how the stencil mask is derived from the rendered glyph content.
    ///
    /// This determines which channel of the glyph rendering is sampled to
    /// construct the stencil mask, which directly influences how strongly paint
    /// effects are applied across the text.
    ///
    /// # Examples
    ///
    /// Use glyph alpha values to control stencil intensity.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let gradient =
    ///     LinearGradient::right().stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 255, 0))]);
    ///
    /// let scene = decal! {
    ///     Text("hello 🐠")
    ///         .stencil(gradient)
    ///         .stencil_type(StencilType::Alpha)
    /// };
    /// ```
    ///
    /// Use glyph luminance values to control stencil intensity based on
    /// brightness.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let gradient = LinearGradient::right()
    ///     .stops([(0.0, Color::rgb(0, 0, 255)), (1.0, Color::rgb(255, 255, 0))]);
    ///
    /// let scene = decal! {
    ///     Text("hello 🐠")
    ///         .stencil(gradient)
    ///         .stencil_type(StencilType::Luminance)
    /// };
    /// ```
    pub fn stencil_type(mut self, value: StencilType) -> Self {
        self.meta.stencil_type(value);
        self
    }
}

impl Background for Text {}
impl Dimensions for Text {}
impl Margin for Text {}
impl Opacity for Text {}
impl Positioning for Text {}
impl Transformation for Text {}
impl TextStyle for Text {}
impl SelfAlignment for Text {}
impl Visibility for Text {}
impl FilterEffects for Text {}
impl Blending for Text {}
