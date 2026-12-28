use crate::utils::IsDefault;

/// Specifies how a gradient is extended beyond its normal bounds.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/spreadMethod>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum SpreadMethod {
    /// The edge colors of the gradient are extended to fill the remaining area.
    #[default]
    Pad,
    /// The gradient is repeated in reverse order beyond its edges.
    Reflect,
    /// The gradient is repeated in the same direction indefinitely.
    Repeat,
}

impl IsDefault for SpreadMethod {}
