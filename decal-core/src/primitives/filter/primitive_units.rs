use crate::utils::IsDefault;

/// The coordinate system used by filter primitives.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/primitiveUnits>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "camelCase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum PrimitiveUnits {
    /// Coordinates are relative to the bounding box of the filtered element.
    ObjectBoundingBox,
    /// Coordinates are interpreted in the current user coordinate system.
    #[default]
    UserSpaceOnUse,
}

impl IsDefault for PrimitiveUnits {}
