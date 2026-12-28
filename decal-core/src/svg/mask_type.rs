use crate::utils::IsDefault;

/// Specifies how mask content is interpreted when compositing.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-type>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum MaskType {
    /// Uses the luminance of the mask content to determine masking.
    #[default]
    Luminance,
    /// Uses the alpha channel of the mask content to determine masking.
    Alpha,
}

impl IsDefault for MaskType {}
