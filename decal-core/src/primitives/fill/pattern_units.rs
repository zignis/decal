use crate::utils::IsDefault;

/// The coordinate system used to position and size a pattern tile.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/patternUnits>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "camelCase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum PatternUnits {
    /// Coordinates are relative to the bounding box of the painted object.
    #[default]
    ObjectBoundingBox,
    /// Coordinates are interpreted in the current user coordinate system.
    UserSpaceOnUse,
}

impl IsDefault for PatternUnits {}
