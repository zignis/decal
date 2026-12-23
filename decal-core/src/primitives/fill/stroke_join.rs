use crate::utils::IsDefault;
use enum_display::EnumDisplay;

/// The shape drawn at the corners of a path when it is stroked.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/stroke-linejoin>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, EnumDisplay)]
pub enum StrokeJoin {
    /// The outer edges of the stroke are extended to meet at a sharp point.
    #[default]
    #[display("miter")]
    Miter,
    /// The corner is rounded.
    #[display("round")]
    Round,
    /// The corner is cut off.
    #[display("bevel")]
    Bevel,
}

impl IsDefault for StrokeJoin {}
