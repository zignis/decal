/// The weight of the font.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum FontWeight {
    /// Thin weight (`100`).
    Thin,
    /// Extra-light weight (`200`).
    ExtraLight,
    /// Light weight (`300`).
    Light,
    /// Normal weight (`400`).
    #[default]
    Normal,
    /// Medium weight (`500`).
    Medium,
    /// Semi-bold weight (`600`).
    SemiBold,
    /// Bold weight (`700`).
    Bold,
    /// Extra-bold weight (`800`).
    ExtraBold,
    /// Black weight (`900`).
    Black,
    /// A custom font weight.
    #[cfg_attr(feature = "serde", serde(untagged))]
    Value(u16),
}

impl From<FontWeight> for cosmic_text::Weight {
    fn from(value: FontWeight) -> Self {
        match value {
            FontWeight::Thin => cosmic_text::Weight::THIN,
            FontWeight::ExtraLight => cosmic_text::Weight::EXTRA_LIGHT,
            FontWeight::Light => cosmic_text::Weight::LIGHT,
            FontWeight::Normal => cosmic_text::Weight::NORMAL,
            FontWeight::Medium => cosmic_text::Weight::MEDIUM,
            FontWeight::SemiBold => cosmic_text::Weight::SEMIBOLD,
            FontWeight::Bold => cosmic_text::Weight::BOLD,
            FontWeight::ExtraBold => cosmic_text::Weight::EXTRA_BOLD,
            FontWeight::Black => cosmic_text::Weight::BLACK,
            FontWeight::Value(value) => cosmic_text::Weight(value),
        }
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::FontWeight;
    use crate::json::{
        FromJson,
        impl_deserialize,
        integer,
    };

    impl_deserialize!([] FontWeight);

    impl FromJson for FontWeight {
        const EXPECTED: &'static str = r#"a number or a font weight like "bold""#;

        fn from_number(number: f32) -> Option<Self> {
            integer(number).map(Self::Value)
        }

        fn from_text(text: &str) -> Option<Self> {
            Some(match text {
                "thin" => Self::Thin,
                "extra_light" => Self::ExtraLight,
                "light" => Self::Light,
                "normal" => Self::Normal,
                "medium" => Self::Medium,
                "semi_bold" => Self::SemiBold,
                "bold" => Self::Bold,
                "extra_bold" => Self::ExtraBold,
                "black" => Self::Black,
                _ => return None,
            })
        }
    }
}
