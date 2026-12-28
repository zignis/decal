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
