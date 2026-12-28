use crate::utils::IsDefault;

/// Controls how pixels outside the bounds of an input image are handled.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/edgeMode>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum EdgeMode {
    /// Extends the input image along each of its borders as necessary by
    /// duplicating the color values at the given edge of the input image.
    #[default]
    Duplicate,
    /// Extends the input image by taking the color values from the opposite
    /// edge of the image.
    Wrap,
    /// Treats pixels outside the image as transparent.
    None,
}

impl IsDefault for EdgeMode {}
