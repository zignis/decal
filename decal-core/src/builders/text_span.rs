#[cfg(feature = "serde")]
pub(crate) use json::SpanRef;

use crate::{
    layout::Typography,
    macros::properties,
    primitives::{
        Ellipsize,
        FontFeature,
        FontStyle,
        FontWeight,
        Paint,
    },
    svg::{
        IntoResources,
        Resource,
    },
};

/// A run of text with its own typography.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    pub(crate) content: String,
    pub(crate) typography: Typography,
    pub(crate) resources: Vec<Resource>,
    pub(crate) hidden: bool,
}

properties!(TextSpan requires ["content"] {
    /// The text of the span.
    "content" => [content],
    /// The font family.
    "family" => [typography.family],
    /// The font size.
    "size" => [typography.size] as Number,
    /// The line height.
    "line_height" => [typography.line_height] as Number,
    /// The font weight.
    "weight" => [typography.weight],
    /// The color of the text.
    "color" => [typography.color],
    /// The font style.
    "style" => [typography.style],
    /// The space between the letters.
    "letter_spacing" => [typography.letter_spacing] as Number,
    /// The OpenType features of the font.
    "features" => [typography.features],
    /// Where text that does not fit is cut off and the number of lines that are
    /// kept.
    "ellipsize" => [typography.ellipsize],
    /// Whether the span is left out.
    "hidden" => [hidden],
});

impl TextSpan {
    /// Creates a new text span.
    ///
    /// Manual construction of [`TextSpan`] is supported, but the [`text!`]
    /// macro is the preferred way to build styled text spans in most cases.
    /// See [`Text::new`] for typical usage patterns.
    ///
    /// [`text!`]: decal_macros::text
    /// [`Text::new`]: crate::builders::Text::new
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

    /// Sets the OpenType features of the font for the text span.
    ///
    /// The spans of a word have the features of the first one.
    pub fn features<T>(mut self, features: T) -> Self
    where
        T: IntoIterator<Item = FontFeature>,
    {
        self.typography.features = Some(features.into_iter().collect());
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

#[cfg(feature = "serde")]
mod json {
    use super::TextSpan;
    use crate::{
        json::{
            FromJson,
            Keys,
            impl_deserialize,
            read_object,
            schema::impl_schema,
            write_object,
        },
        layout::Typography,
    };
    use serde::{
        Serialize,
        Serializer,
        de::MapAccess,
    };

    /// A span of a text node with the typography of the node.
    pub(crate) struct SpanRef<'a> {
        pub(crate) span: &'a TextSpan,
        pub(crate) typography: &'a Typography,
    }

    impl Serialize for SpanRef<'_> {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            // a span without a style is just its content
            if self.span.typography == *self.typography && !self.span.hidden {
                return serializer.serialize_str(&self.span.content);
            }

            let inherited = TextSpan {
                typography: self.typography.clone(),
                ..TextSpan::new(String::new())
            };

            write_object(self.span, &inherited, serializer)
        }
    }

    impl_deserialize!([] TextSpan);

    impl FromJson for TextSpan {
        const EXPECTED: &'static str = "a string or a span object";

        fn from_text(content: &str) -> Option<Self> {
            Some(Self::new(content.to_string()))
        }

        fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
        where
            A: MapAccess<'de>,
        {
            read_object("span", Self::new(String::new()), object, Keys::default())
        }
    }

    impl_schema!("TextSpan" [] TextSpan, |generator| {
        let span = Self::new(String::new());
        json_schema!({
            "anyOf": [{ "type": "string" }, object_schema("StyledSpan", &span, generator)],
        })
    });
}
