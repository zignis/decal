use crate::utils::IsDefault;
use std::fmt::{
    Display,
    Formatter,
};

#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, strum::Display)]
#[strum(serialize_all = "camelCase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
enum Align {
    #[cfg_attr(feature = "serde", serde(rename = "align_none"))]
    None,
    XMinYMin,
    XMidYMin,
    XMaxYMin,
    XMinYMid,
    XMidYMid,
    XMaxYMid,
    XMinYMax,
    XMidYMax,
    XMaxYMax,
}

#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
enum MeetOrSlice {
    Meet,
    Slice,
}

/// Controls how a view box is scaled and aligned within its viewport.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/preserveAspectRatio>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
pub struct PreserveAspectRatio(Align, MeetOrSlice);

impl Default for PreserveAspectRatio {
    fn default() -> Self {
        Self(Align::XMidYMid, MeetOrSlice::Meet)
    }
}

impl IsDefault for PreserveAspectRatio {}

impl PreserveAspectRatio {
    /// Creates a new [`PreserveAspectRatio`] instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Disables aspect ratio preservation (non-uniform scaling).
    pub fn align_none(mut self) -> Self {
        self.0 = Align::None;
        self
    }

    /// Aligns the view box to the top-left corner of the viewport.
    pub fn x_min_y_min(mut self) -> Self {
        self.0 = Align::XMinYMin;
        self
    }
    /// Aligns the view box to the top-center of the viewport.
    pub fn x_mid_y_min(mut self) -> Self {
        self.0 = Align::XMidYMin;
        self
    }

    /// Aligns the view box to the top-right corner of the viewport.
    pub fn x_max_y_min(mut self) -> Self {
        self.0 = Align::XMaxYMin;
        self
    }

    /// Aligns the view box to the middle-left of the viewport.
    pub fn x_min_y_mid(mut self) -> Self {
        self.0 = Align::XMinYMid;
        self
    }

    /// Aligns the view box to the center of the viewport.
    pub fn x_mid_y_mid(mut self) -> Self {
        self.0 = Align::XMidYMid;
        self
    }

    /// Aligns the view box to the middle-right of the viewport.
    pub fn x_max_y_mid(mut self) -> Self {
        self.0 = Align::XMaxYMid;
        self
    }

    /// Aligns the view box to the bottom-left corner of the viewport.
    pub fn x_min_y_max(mut self) -> Self {
        self.0 = Align::XMinYMax;
        self
    }

    /// Aligns the view box to the bottom-center of the viewport.
    pub fn x_mid_y_max(mut self) -> Self {
        self.0 = Align::XMidYMax;
        self
    }

    /// Aligns the view box to the bottom-right corner of the viewport.
    pub fn x_max_y_max(mut self) -> Self {
        self.0 = Align::XMaxYMax;
        self
    }

    /// Scales the view box to fit entirely within the viewport. This preserves
    /// the entire content without clipping.
    pub fn meet(mut self) -> Self {
        self.1 = MeetOrSlice::Meet;
        self
    }

    /// Scales the view box to fill the viewport completely. This may clip parts
    /// of the content.
    pub fn slice(mut self) -> Self {
        self.1 = MeetOrSlice::Slice;
        self
    }
}

impl Display for PreserveAspectRatio {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.0, self.1)
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::{
        MeetOrSlice,
        PreserveAspectRatio,
    };
    use crate::json::{
        FromJson,
        Pair,
        from_name,
        impl_deserialize,
        schema::impl_schema,
    };
    use serde::{
        Deserialize,
        Serialize,
        Serializer,
        de::{
            SeqAccess,
            value::SeqAccessDeserializer,
        },
    };

    impl_deserialize!([] PreserveAspectRatio);

    impl FromJson for PreserveAspectRatio {
        const EXPECTED: &'static str =
            r#"an alignment like "x_min_y_min", "meet" or "slice", or a list with both"#;

        fn from_text(text: &str) -> Option<Self> {
            let Self(align, scale) = Self::default();
            match from_name(text) {
                Some(align) => Some(Self(align, scale)),
                None => from_name(text).map(|scale| Self(align, scale)),
            }
        }

        fn from_list<'de, A>(list: A) -> Result<Self, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let Pair(align, scale) = Pair::deserialize(SeqAccessDeserializer::new(list))?;
            Ok(Self(align, scale))
        }
    }

    impl Serialize for PreserveAspectRatio {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let &Self(align, scale) = self;
            match scale {
                MeetOrSlice::Meet => align.serialize(serializer),
                MeetOrSlice::Slice => Pair(align, scale).serialize(serializer),
            }
        }
    }

    impl_schema!("PreserveAspectRatio" [] PreserveAspectRatio, |generator| {
        use super::Align;

        json_schema!({
            "anyOf": [
                generator.subschema_for::<Align>(),
                generator.subschema_for::<MeetOrSlice>(),
                generator.subschema_for::<Pair<Align, MeetOrSlice>>(),
            ],
        })
    });
}
