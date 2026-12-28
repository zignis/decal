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

#[cfg(feature = "serde")]
mod json {
    use super::FontFeatures;
    use crate::json::{
        FromJson,
        Key,
        Strict,
        expected,
        impl_deserialize,
        schema::impl_schema,
    };
    use serde::{
        Serialize,
        Serializer,
        de::{
            Error as _,
            MapAccess,
        },
        ser::{
            Error as _,
            SerializeMap,
        },
    };
    use std::collections::BTreeMap;

    /// Returns `true` if OpenType allows the characters of a tag.
    fn is_valid(tag: &[u8; 4]) -> bool {
        tag.iter().all(|byte| matches!(byte, b' '..=b'~'))
    }

    impl Serialize for FontFeatures {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let Self(entries) = self;
            let mut object = serializer.serialize_map(Some(entries.len()))?;

            for (tag, value) in entries {
                if !is_valid(tag) {
                    return Err(S::Error::custom(format_args!(
                        "JSON cannot have the font feature {tag:?}"
                    )));
                }

                object.serialize_entry(&String::from_utf8_lossy(tag), value)?;
            }

            object.end()
        }
    }

    impl_deserialize!([] FontFeatures);

    impl FromJson for FontFeatures {
        const EXPECTED: &'static str = r#"an object like { "ss01": 1 }"#;

        fn from_object<'de, A>(mut object: A) -> Result<Self, A::Error>
        where
            A: MapAccess<'de>,
        {
            let mut entries = BTreeMap::new();

            while let Some(Key(name)) = object.next_key()? {
                let Some(tag) = name.as_bytes().try_into().ok().filter(is_valid) else {
                    return Err(expected("a tag of 4 characters", format_args!("{name:?}")));
                };

                // `null` is the same as no key
                let value: Option<Strict<u32>> = object.next_value()?;

                if entries.insert(tag, value).is_some() {
                    return Err(A::Error::custom(format_args!("duplicate field `{name}`")));
                }
            }

            let mut features = BTreeMap::new();

            for (tag, value) in entries {
                if let Some(Strict(value)) = value {
                    features.insert(tag, value);
                }
            }

            Ok(Self(features))
        }
    }

    impl_schema!("FontFeatures" [] FontFeatures, |generator| json_schema!({
        "examples": [{ "ss01": 1, "calt": 0 }],
        "type": "object",
        "patternProperties": { "^[ -~]{4}$": generator.subschema_for::<Option<u32>>() },
        "additionalProperties": false,
    }));
}
