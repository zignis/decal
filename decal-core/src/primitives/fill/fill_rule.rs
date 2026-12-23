use crate::utils::IsDefault;
use enum_display::EnumDisplay;

/// Decides which parts of a path are inside its shape and filled.
///
/// # Reference
///
/// <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/fill-rule>
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default, EnumDisplay)]
pub enum FillRule {
    /// A point is inside if the path winds around it a non-zero number of
    /// times.
    #[default]
    #[display("nonzero")]
    NonZero,
    /// A point is inside if a ray from it crosses the path an odd number of
    /// times.
    #[display("evenodd")]
    EvenOdd,
}

impl IsDefault for FillRule {}
