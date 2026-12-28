use crate::utils::IsDefault;

/// Decides which parts of a path are inside its shape and filled.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/fill-rule>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum FillRule {
    /// A point is inside if the path winds around it a non-zero number of
    /// times.
    #[default]
    NonZero,
    /// A point is inside if a ray from it crosses the path an odd number of
    /// times.
    EvenOdd,
}

impl IsDefault for FillRule {}
