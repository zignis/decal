use std::collections::BTreeMap;

/// The tag of an OpenType feature.
type Tag = [u8; 4];

/// An OpenType feature of a font.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct FontFeature {
    tag: Tag,
    value: u32,
}

impl FontFeature {
    /// Creates a feature with a value.
    pub const fn new(tag: &[u8; 4], value: u32) -> Self {
        Self { tag: *tag, value }
    }

    /// Creates a feature that is turned on.
    pub const fn on(tag: &[u8; 4]) -> Self {
        Self::new(tag, 1)
    }

    /// Creates a feature that is turned off.
    pub const fn off(tag: &[u8; 4]) -> Self {
        Self::new(tag, 0)
    }
}

/// The features of a text with their values.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FontFeatures(pub(crate) BTreeMap<Tag, u32>);

impl FromIterator<FontFeature> for FontFeatures {
    fn from_iter<I>(features: I) -> Self
    where
        I: IntoIterator<Item = FontFeature>,
    {
        let entries = features
            .into_iter()
            .map(|FontFeature { tag, value }| (tag, value));
        Self(entries.collect())
    }
}

impl From<&FontFeatures> for cosmic_text::FontFeatures {
    fn from(FontFeatures(entries): &FontFeatures) -> Self {
        let mut features = Self::new();

        for (tag, value) in entries {
            features.set(cosmic_text::FeatureTag::new(tag), *value);
        }

        features
    }
}
