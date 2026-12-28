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
pub(crate) enum Align {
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
pub(crate) enum MeetOrSlice {
    Meet,
    Slice,
}

/// Controls how a view box is scaled and aligned within its viewport.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/preserveAspectRatio>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
pub struct PreserveAspectRatio(pub(crate) Align, pub(crate) MeetOrSlice);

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
