use crate::utils::IsDefault;

/// The shape drawn at the corners of a path when it is stroked.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/stroke-linejoin>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum StrokeJoin {
    /// The outer edges of the stroke are extended to meet at a sharp point.
    #[default]
    Miter,
    /// The corner is rounded.
    Round,
    /// The corner is cut off.
    Bevel,
}

impl IsDefault for StrokeJoin {}
