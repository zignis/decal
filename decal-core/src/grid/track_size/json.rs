use super::{
    MaxTrackSize,
    MinTrackSize,
    TrackSize,
    fit_content,
    flex,
    minmax,
};
use crate::{
    json::{
        FromJson,
        Number,
        Pair,
        finite,
        from_name,
        impl_deserialize,
        parse_number,
        read_variant,
        schema::impl_schema,
    },
    primitives::LengthPercentage,
};
use serde::{
    Deserialize,
    Serialize,
    Serializer,
    de::MapAccess,
};

/// A size of a track that depends on its content.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
enum ContentSize {
    /// The size of the content or more if there is free space.
    Auto,
    /// The size of the content if it wraps wherever possible.
    MinContent,
    /// The size of the content if it does not wrap.
    MaxContent,
}

impl From<ContentSize> for MinTrackSize {
    fn from(size: ContentSize) -> Self {
        match size {
            ContentSize::Auto => Self::Auto,
            ContentSize::MinContent => Self::MinContent,
            ContentSize::MaxContent => Self::MaxContent,
        }
    }
}

impl_deserialize!([] MinTrackSize);

impl FromJson for MinTrackSize {
    const EXPECTED: &'static str = r#"a size like 100, "50%" or "auto""#;

    fn from_number(number: f32) -> Option<Self> {
        LengthPercentage::from_number(number).map(Self::Length)
    }

    fn from_text(text: &str) -> Option<Self> {
        match from_name::<ContentSize>(text) {
            Some(size) => Some(size.into()),
            None => LengthPercentage::from_text(text).map(Self::Length),
        }
    }
}

impl Serialize for MinTrackSize {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Length(length) => length.serialize(serializer),
            Self::MinContent => serializer.serialize_str("min_content"),
            Self::MaxContent => serializer.serialize_str("max_content"),
        }
    }
}

impl_schema!(inline [] MinTrackSize, |generator| json_schema!({
    "anyOf": [
        generator.subschema_for::<LengthPercentage>(),
        generator.subschema_for::<ContentSize>(),
    ],
}));

/// The maximum size of a track that is an object.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
enum MaxObject {
    /// The size of the content up to a limit.
    FitContent(LengthPercentage),
}

impl_deserialize!([] MaxTrackSize);

impl FromJson for MaxTrackSize {
    const EXPECTED: &'static str = r#"a size like 100, "50%", "1fr" or "auto""#;

    fn from_number(number: f32) -> Option<Self> {
        MinTrackSize::from_number(number).map(Self::from)
    }

    fn from_text(text: &str) -> Option<Self> {
        match text.strip_suffix("fr") {
            Some(share) => parse_number(share, 0).map(|share| Self::Fr(share.get())),
            None => MinTrackSize::from_text(text).map(Self::from),
        }
    }

    fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
    where
        A: MapAccess<'de>,
    {
        let MaxObject::FitContent(limit) = read_variant(object)?;
        Ok(Self::FitContent(limit))
    }
}

impl Serialize for MaxTrackSize {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Auto => MinTrackSize::Auto.serialize(serializer),
            Self::Length(length) => length.serialize(serializer),
            Self::Fr(share) => serializer.collect_str(&format_args!("{}fr", finite(*share)?)),
            Self::MinContent => MinTrackSize::MinContent.serialize(serializer),
            Self::MaxContent => MinTrackSize::MaxContent.serialize(serializer),
            Self::FitContent(limit) => {
                // name and index of the enum are not in the JSON
                serializer.serialize_newtype_variant("", 0, "fit_content", limit)
            }
        }
    }
}

impl_schema!(inline [] MaxTrackSize, |generator| track_schema::<MaxObject>(generator));

/// The size of a track that is an object with the name of a function.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
enum TrackObject {
    /// A size between a minimum and a maximum.
    Minmax(Pair<MinTrackSize, MaxTrackSize>),
    /// The size of the content up to a limit.
    FitContent(LengthPercentage),
    /// A share of the free space; even if it is too small for the content.
    Flex(Number<f32>),
}

impl From<TrackObject> for TrackSize {
    fn from(track: TrackObject) -> Self {
        match track {
            TrackObject::Minmax(Pair(min, max)) => minmax(min, max),
            TrackObject::FitContent(limit) => fit_content(limit),
            TrackObject::Flex(Number(share)) => flex(share),
        }
    }
}

impl_deserialize!([] TrackSize);

impl FromJson for TrackSize {
    const EXPECTED: &'static str =
        r#"a track like 100, "50%", "1fr", "auto" or { "minmax": [100, "1fr"] }"#;

    fn from_number(number: f32) -> Option<Self> {
        MaxTrackSize::from_number(number).map(Self::from)
    }

    fn from_text(text: &str) -> Option<Self> {
        MaxTrackSize::from_text(text).map(Self::from)
    }

    fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
    where
        A: MapAccess<'de>,
    {
        read_variant::<_, TrackObject>(object).map(Self::from)
    }
}

impl Serialize for TrackSize {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if *self == Self::from(self.max) {
            self.max.serialize(serializer)
        } else {
            serializer.serialize_newtype_variant("", 0, "minmax", &(self.min, self.max))
        }
    }
}

impl_schema!("Track" [] TrackSize, |generator| track_schema::<TrackObject>(generator));

/// Returns the schema of a track size that can be an object of the type `T`.
#[cfg(feature = "schemars")]
pub(in crate::grid) fn track_schema<T>(
    generator: &mut schemars::SchemaGenerator,
) -> schemars::Schema
where
    T: schemars::JsonSchema,
{
    schemars::json_schema!({
        "examples": ["1fr"],
        "anyOf": [
            generator.subschema_for::<LengthPercentage>(),
            crate::json::unit_schema("fr"),
            generator.subschema_for::<ContentSize>(),
            generator.subschema_for::<T>(),
        ],
    })
}
