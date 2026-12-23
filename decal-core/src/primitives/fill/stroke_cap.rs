use crate::utils::IsDefault;
use enum_display::EnumDisplay;

/// The shape drawn at the ends of open subpaths when they are stroked.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/stroke-linecap>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, EnumDisplay)]
pub enum StrokeCap {
    /// The stroke ends exactly at the end point.
    #[default]
    #[display("butt")]
    Butt,
    /// The stroke ends with a half circle past the end point.
    #[display("round")]
    Round,
    /// The stroke ends with a half square past the end point.
    #[display("square")]
    Square,
}

impl IsDefault for StrokeCap {}
