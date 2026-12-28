use crate::utils::IsDefault;

/// The shape drawn at the ends of open subpaths when they are stroked.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/stroke-linecap>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum StrokeCap {
    /// The stroke ends exactly at the end point.
    #[default]
    Butt,
    /// The stroke ends with a half circle past the end point.
    Round,
    /// The stroke ends with a half square past the end point.
    Square,
}

impl IsDefault for StrokeCap {}
