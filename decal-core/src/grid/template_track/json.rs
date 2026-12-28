use super::{
    RepetitionCount,
    TemplateTrack,
    repeat,
};
#[cfg(feature = "schemars")]
use crate::grid::track_size::track_schema;
use crate::{
    grid::{
        MaxTrackSize,
        MinTrackSize,
        TrackSize,
        fit_content,
        flex,
        minmax,
    },
    json::{
        FromJson,
        List,
        Number,
        Pair,
        from_name,
        impl_deserialize,
        integer,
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
    ser::SerializeStructVariant,
};

/// A number of repetitions that depends on the size of the grid.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
enum AutoCount {
    /// As often as the tracks fit into the grid.
    AutoFill,
    /// As often as the tracks fit into the grid without the empty tracks.
    AutoFit,
}

impl_deserialize!([] RepetitionCount);

impl FromJson for RepetitionCount {
    const EXPECTED: &'static str = r#"a number of repetitions, "auto_fill" or "auto_fit""#;

    fn from_number(number: f32) -> Option<Self> {
        integer(number).map(Self::Count)
    }

    fn from_text(text: &str) -> Option<Self> {
        Some(match from_name(text)? {
            AutoCount::AutoFill => Self::AutoFill,
            AutoCount::AutoFit => Self::AutoFit,
        })
    }
}

impl Serialize for RepetitionCount {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Count(count) => serializer.serialize_u16(*count),
            Self::AutoFill => serializer.serialize_str("auto_fill"),
            Self::AutoFit => serializer.serialize_str("auto_fit"),
        }
    }
}

impl_schema!(inline [] RepetitionCount, |generator| json_schema!({
    "anyOf": [generator.subschema_for::<u16>(), generator.subschema_for::<AutoCount>()],
}));

/// Tracks that are repeated.
#[derive(Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = r#"an object like { "count": 3, "tracks": "1fr" }"#
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
struct Repetition {
    /// How often the tracks are repeated.
    count: RepetitionCount,
    /// The tracks of a repetition.
    tracks: List<TrackSize>,
    /// The names of the lines before, between and after the tracks.
    line_names: Option<Vec<Vec<String>>>,
}

/// A track of a grid template that is an object with the name of a function.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
enum TemplateObject {
    /// Repeats tracks.
    Repeat(Repetition),
    /// A number of tracks that all have the same size.
    EvenlySizedTracks(u16),
    /// A size between a minimum and a maximum.
    Minmax(Pair<MinTrackSize, MaxTrackSize>),
    /// The size of the content up to a limit.
    FitContent(LengthPercentage),
    /// A share of the free space; even if it is too small for the content.
    Flex(Number<f32>),
}

impl From<TemplateObject> for TemplateTrack {
    fn from(track: TemplateObject) -> Self {
        match track {
            TemplateObject::Repeat(repetition) => Self::Repeat {
                count: repetition.count,
                tracks: repetition.tracks.0,
                line_names: repetition.line_names.unwrap_or_default(),
            },
            TemplateObject::EvenlySizedTracks(count) => repeat(count, vec![flex(1.0)]),
            TemplateObject::Minmax(Pair(min, max)) => minmax(min, max),
            TemplateObject::FitContent(limit) => fit_content(limit),
            TemplateObject::Flex(Number(share)) => flex(share),
        }
    }
}

impl_deserialize!([] TemplateTrack);

impl FromJson for TemplateTrack {
    const EXPECTED: &'static str =
        r#"a track like "1fr" or { "repeat": { "count": 3, "tracks": "1fr" } }"#;

    fn from_number(number: f32) -> Option<Self> {
        TrackSize::from_number(number).map(Self::Single)
    }

    fn from_text(text: &str) -> Option<Self> {
        TrackSize::from_text(text).map(Self::Single)
    }

    fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
    where
        A: MapAccess<'de>,
    {
        read_variant::<_, TemplateObject>(object).map(Self::from)
    }
}

impl Serialize for TemplateTrack {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Single(track) => track.serialize(serializer),
            Self::Repeat {
                count,
                tracks,
                line_names,
            } => {
                // name, index and number of fields are not in the JSON
                let mut repeat = serializer.serialize_struct_variant("", 0, "repeat", 3)?;
                repeat.serialize_field("count", count)?;
                repeat.serialize_field("tracks", &List(tracks.iter().collect()))?;

                if !line_names.is_empty() {
                    repeat.serialize_field("line_names", line_names)?;
                }

                repeat.end()
            }
        }
    }
}

impl_schema!("TemplateTrack" [] TemplateTrack, |generator| {
    track_schema::<TemplateObject>(generator)
});
