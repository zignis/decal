/// The color space used for interpolating colors in gradients and filters.
///
/// Defaults to:
/// - [`Srgb`](Self::SRgb) for gradients.
/// - [`LinearRgb`](Self::LinearRgb) for filters.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, strum::Display)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum ColorInterpolation {
    /// Performs color interpolation in the standard sRGB color space.
    ///
    /// Default value for gradients.
    #[strum(serialize = "sRGB")]
    #[cfg_attr(feature = "serde", serde(rename = "srgb"))]
    SRgb,
    /// Performs color interpolation in linear RGB color space.
    ///
    /// Default value for filters.
    #[strum(serialize = "linearRGB")]
    LinearRgb,
}

impl ColorInterpolation {
    /// Returns the attribute for a filter or a filter primitive.
    ///
    /// Returns `None` for the default value.
    pub(crate) fn filter_attr(self) -> Option<(&'static str, (Self,))> {
        match self {
            Self::LinearRgb => None,
            _ => Some(("color-interpolation-filters", (self,))),
        }
    }
}
