use super::NodeData;
use crate::{
    attributes::IntoPaintStack,
    capabilities::*,
    layout::{
        Node,
        NodeKind,
        StencilScope,
        StencilType,
        TextMeta,
        Typography,
    },
    macros::impl_sealed,
    primitives::{
        Ellipsize,
        FontStyle,
        FontWeight,
        Paint,
    },
    svg::{
        IntoResources,
        Resource,
    },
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

//

/// A run of text with its own typography.
#[derive(Debug, Clone)]
pub struct TextSpan {
    pub(crate) content: String,
    pub(crate) typography: Typography,
    pub(crate) resources: Vec<Resource>,
    pub(crate) hidden: bool,
}

impl TextSpan {
    /// Creates a new text span.
    ///
    /// Manual construction of [`TextSpan`] is supported, but the [`text!`]
    /// macro is the preferred way to build styled text spans in most cases.
    /// See [`Text::new`] for typical usage patterns.
    ///
    /// [`text!`]: decal_macros::text
    pub fn new(content: String) -> Self {
        Self {
            content,
            typography: Typography::default(),
            resources: Vec::new(),
            hidden: false,
        }
    }

    /// Sets the font family for the text span.
    pub fn family<T>(mut self, family: T) -> Self
    where
        T: Into<Option<String>>,
    {
        self.typography.family = family.into();
        self
    }

    /// Sets the font size for the text span.
    pub fn size<T>(mut self, size: T) -> Self
    where
        T: Into<Option<f32>>,
    {
        self.typography.size = size.into();
        self
    }

    /// Sets the line height for the text span.
    pub fn line_height<T>(mut self, line_height: T) -> Self
    where
        T: Into<Option<f32>>,
    {
        self.typography.line_height = line_height.into();
        self
    }

    /// Sets the font weight for the text span.
    pub fn weight<T>(mut self, weight: T) -> Self
    where
        T: Into<Option<FontWeight>>,
    {
        self.typography.weight = weight.into();
        self
    }

    /// Sets the text color for the span.
    pub fn color<T>(mut self, color: T) -> Self
    where
        T: Into<Option<Paint>>,
    {
        self.typography.color = color.into();

        if let Some(color) = &self.typography.color {
            self.resources.extend(color.clone().into_resources());
        }

        self
    }

    /// Sets the font style for the text span.
    pub fn style<T>(mut self, style: T) -> Self
    where
        T: Into<Option<FontStyle>>,
    {
        self.typography.style = style.into();
        self
    }

    /// Sets the letter spacing for the text span.
    pub fn letter_spacing<T>(mut self, letter_spacing: T) -> Self
    where
        T: Into<Option<f32>>,
    {
        self.typography.letter_spacing = letter_spacing.into();
        self
    }

    /// Sets the ellipsis behavior for the text span.
    pub fn ellipsize<T>(mut self, value: T) -> Self
    where
        T: Into<Option<Ellipsize>>,
    {
        self.typography.ellipsize = value.into();
        self
    }

    /// Marks the text span as hidden or visible.
    pub fn hidden(mut self, value: bool) -> Self {
        self.hidden = value;
        self
    }
}

/// Conversion trait for values that can be interpreted as a text span.
pub trait IntoTextSpan {
    /// Converts the value into a [`TextSpan`].
    fn into_text_span(self) -> TextSpan;
}

/// Converts a string slice into a text span.
impl IntoTextSpan for &str {
    fn into_text_span(self) -> TextSpan {
        TextSpan::new(self.to_string())
    }
}

/// Converts an owned string into a text span.
impl IntoTextSpan for String {
    fn into_text_span(self) -> TextSpan {
        TextSpan::new(self)
    }
}

/// Identity conversion for an existing text span.
impl IntoTextSpan for TextSpan {
    fn into_text_span(self) -> TextSpan {
        self
    }
}

/// Conversion trait for values that can be expanded into multiple text spans.
pub trait IntoText {
    /// Converts the value into a collection of text spans.
    fn into_text_spans(self) -> Vec<TextSpan>;
}

/// Converts a string slice into a single text span.
impl IntoText for &str {
    fn into_text_spans(self) -> Vec<TextSpan> {
        vec![self.into_text_span()]
    }
}

/// Converts an owned string into a single text span.
impl IntoText for String {
    fn into_text_spans(self) -> Vec<TextSpan> {
        vec![self.into_text_span()]
    }
}

/// Converts a collection of span-like values into text spans.
impl<T> IntoText for Vec<T>
where
    T: IntoTextSpan,
{
    fn into_text_spans(self) -> Vec<TextSpan> {
        self.into_iter().map(IntoTextSpan::into_text_span).collect()
    }
}
