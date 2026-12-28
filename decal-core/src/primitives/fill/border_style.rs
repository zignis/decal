/// The border style of a node.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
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
