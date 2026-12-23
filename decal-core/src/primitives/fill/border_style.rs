/// The border style of a node.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default)]
#[non_exhaustive]
pub enum BorderStyle {
    /// A solid line.
    #[default]
    Solid,
    /// A series of square-ended dashes.
    Dashed,
    /// A series of round dots.
    Dotted,
    /// Two solid lines with a gap between them where each one is a third of the
    /// border width.
    Double,
}
