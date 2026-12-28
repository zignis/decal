#[cfg(feature = "serde")]
pub(super) use json::{
    LAYER,
    LAYER_TYPES,
    read_paint,
};

use crate::{
    primitives::{
        Color,
        ImagePaint,
        LinearGradient,
        Pattern,
        RadialGradient,
    },
    svg::ResourceIri,
};
use std::fmt::Display;

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub(crate) enum PaintInner {
    #[default]
    None,
    Color(Color),
    Image(ImagePaint),
    LinearGradient(LinearGradient),
    RadialGradient(RadialGradient),
    Pattern(Pattern),
}

/// The paint value.
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct Paint(pub(crate) PaintInner);

impl Paint {
    /// Creates a new [`Paint`] value representing no paint.
    pub const fn none() -> Self {
        Self(PaintInner::None)
    }

    /// Creates a [`Paint`] value from a solid color.
    pub const fn color(color: Color) -> Self {
        Self(PaintInner::Color(color))
    }

    /// Creates a [`Paint`] value from an image.
    pub fn image(image: ImagePaint) -> Self {
        Self(PaintInner::Image(image))
    }

    /// Creates a [`Paint`] value from a [`LinearGradient`].
    pub const fn linear_gradient(linear_gradient: LinearGradient) -> Self {
        Self(PaintInner::LinearGradient(linear_gradient))
    }

    /// Creates a [`Paint`] value from a [`RadialGradient`].
    pub const fn radial_gradient(radial_gradient: RadialGradient) -> Self {
        Self(PaintInner::RadialGradient(radial_gradient))
    }

    /// Creates a [`Paint`] value from a [`Pattern`].
    pub const fn pattern(pattern: Pattern) -> Self {
        Self(PaintInner::Pattern(pattern))
    }

    /// Returns `true` if this paint is none.
    pub(crate) fn is_none(&self) -> bool {
        matches!(self, Paint(PaintInner::None))
    }
}

impl Display for Paint {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            PaintInner::None => f.write_str("none"),
            PaintInner::Color(color) => color.fmt(f),
            PaintInner::LinearGradient(gradient) => gradient.iri().url().fmt(f),
            PaintInner::RadialGradient(gradient) => gradient.iri().url().fmt(f),
            PaintInner::Pattern(pattern) => pattern.iri().url().fmt(f),
            PaintInner::Image(image) => image.iri().url().fmt(f),
        }
    }
}

macro_rules! impl_from_paint {
    ($($ty:ty => $ctor:ident),* $(,)?) => {
        $(
            impl From<$ty> for Paint {
                fn from(value: $ty) -> Self {
                    Paint::$ctor(value)
                }
            }

            impl From<$ty> for Option<Paint> {
                fn from(value: $ty) -> Self {
                    Some(Paint::$ctor(value))
                }
            }
        )*
    };
}

impl_from_paint!(
    Color => color,
    LinearGradient => linear_gradient,
    RadialGradient => radial_gradient,
    Pattern => pattern,
    ImagePaint => image,
);

#[cfg(feature = "serde")]
mod json {
    use super::{
        Paint,
        PaintInner,
    };
    use crate::{
        json::{
            Entries,
            FromJson,
            Keys,
            impl_deserialize,
            read_object,
            read_type,
            schema::impl_schema,
            write_typed_object,
        },
        primitives::{
            Color,
            ImagePaint,
            LinearGradient,
            Pattern,
            RadialGradient,
        },
    };
    use serde::{
        Serialize,
        Serializer,
        de::{
            Error,
            MapAccess,
        },
    };

    const NONE: &str = "none";
    const LINEAR_GRADIENT: &str = "linear_gradient";
    const RADIAL_GRADIENT: &str = "radial_gradient";
    const PATTERN: &str = "pattern";
    const IMAGE: &str = "image";
    pub(crate) const LAYER: &str = "layer";

    const PAINT_TYPES: &[&str] = &[LINEAR_GRADIENT, RADIAL_GRADIENT, PATTERN, IMAGE];
    pub(crate) const LAYER_TYPES: &[&str] =
        &[LINEAR_GRADIENT, RADIAL_GRADIENT, PATTERN, IMAGE, LAYER];

    impl Serialize for Paint {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            match &self.0 {
                PaintInner::None => serializer.serialize_str(NONE),
                PaintInner::Color(color) => color.serialize(serializer),
                PaintInner::LinearGradient(gradient) => {
                    write_typed_object(LINEAR_GRADIENT, gradient, serializer)
                }
                PaintInner::RadialGradient(gradient) => {
                    write_typed_object(RADIAL_GRADIENT, gradient, serializer)
                }
                PaintInner::Pattern(pattern) => write_typed_object(PATTERN, pattern, serializer),
                PaintInner::Image(image) => write_typed_object(IMAGE, image, serializer),
            }
        }
    }

    impl_deserialize!([] Paint);

    impl FromJson for Paint {
        const EXPECTED: &'static str = "a CSS color or a paint object";

        fn from_text(text: &str) -> Option<Self> {
            if text == NONE {
                Some(Self::none())
            } else {
                Color::from_text(text).map(Self::color)
            }
        }

        fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
        where
            A: MapAccess<'de>,
        {
            let (name, entries, keys) = read_type(object)?;
            read_paint(&name, PAINT_TYPES, entries, keys)
        }
    }

    /// Reads the paint with the given type. `types` are the valid types in
    /// errors.
    pub(crate) fn read_paint<'de, A>(
        name: &str,
        types: &'static [&'static str],
        entries: Entries<A>,
        keys: Keys,
    ) -> Result<Paint, A::Error>
    where
        A: MapAccess<'de>,
    {
        let paint = match name {
            LINEAR_GRADIENT => read_object(name, LinearGradient::new(), entries, keys)?.into(),
            RADIAL_GRADIENT => read_object(name, RadialGradient::new(), entries, keys)?.into(),
            PATTERN => read_object(name, Pattern::default(), entries, keys)?.into(),
            IMAGE => read_object(name, ImagePaint::default(), entries, keys)?.into(),
            _ => return Err(A::Error::unknown_variant(name, types)),
        };

        Ok(paint)
    }

    impl_schema!("Paint" [] Paint, |generator| {
        let linear_gradient = LinearGradient::new();
        let radial_gradient = RadialGradient::new();

        json_schema!({
            "anyOf": [
                { "const": NONE },
                generator.subschema_for::<Color>(),
                typed_object_schema("LinearGradient", LINEAR_GRADIENT, &linear_gradient, generator),
                typed_object_schema("RadialGradient", RADIAL_GRADIENT, &radial_gradient, generator),
                typed_object_schema("Pattern", PATTERN, &Pattern::default(), generator),
                typed_object_schema("ImagePaint", IMAGE, &ImagePaint::default(), generator),
            ],
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_none() {
        assert_eq!(Paint::none().to_string(), "none");
    }

    #[test]
    fn converts_into_optional_paint() {
        let paint: Option<Paint> = Color::rgb(255, 0, 0).into();
        assert_eq!(
            paint.map(|p| p.to_string()).as_deref(),
            Some("rgb(255,0,0)")
        );
    }

    #[test]
    fn is_none() {
        assert!(Paint::none().is_none());
        assert!(!Paint::color(Color::default()).is_none());
    }

    #[test]
    fn renders_color_paint() {
        assert_eq!(Paint::color(Color::rgb(1, 2, 3)).to_string(), "rgb(1,2,3)");
    }

    #[test]
    fn renders_linear_gradient_paint() {
        let lg = LinearGradient::new();
        assert_eq!(
            Paint::linear_gradient(lg.clone()).to_string(),
            format!(r"url(#{})", lg.iri())
        );
    }

    #[test]
    fn renders_radial_gradient_paint() {
        let rg = RadialGradient::new();
        assert_eq!(
            Paint::radial_gradient(rg.clone()).to_string(),
            format!(r"url(#{})", rg.iri())
        );
    }
}
