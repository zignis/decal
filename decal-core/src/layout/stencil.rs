use crate::{
    primitives::PaintStack,
    svg::MaskType,
};

/// Specifies which glyphs participate in stencil mask generation.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum StencilScope {
    /// Includes only plain glyphs when generating the stencil mask.
    ///
    /// Color glyphs such are rendered normally outside the mask.
    VectorGlyphs,
    /// Includes all glyphs when generating the stencil mask.
    #[default]
    AllGlyphs,
}

/// Specifies how the stencil mask is derived from glyphs.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum StencilType {
    /// Uses the alpha channel of the glyphs to control stencil opacity.
    ///
    /// Transparent regions contribute less to the mask, while opaque regions
    /// contribute more.
    #[default]
    Alpha,
    /// Uses the luminance (brightness) of the glyphs to control stencil
    /// opacity.
    ///
    /// Brighter regions contribute more to the mask, regardless of
    /// transparency.
    Luminance,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Stencil {
    /// Stencil source/base.
    pub(crate) paint: PaintStack,
    pub(crate) scope: StencilScope,
    pub(crate) r#type: StencilType,
}

impl Stencil {
    /// Returns `true` if no stencil paint is configured.
    pub(crate) fn is_none(&self) -> bool {
        self.paint.is_none()
    }
}

impl From<StencilType> for MaskType {
    #[inline]
    fn from(value: StencilType) -> Self {
        match value {
            StencilType::Alpha => MaskType::Alpha,
            StencilType::Luminance => MaskType::Luminance,
        }
    }
}
