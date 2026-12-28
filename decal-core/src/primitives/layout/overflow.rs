/// Controls how content that overflows the bounds of a node is handled.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Overflow {
    /// Overflowing content is visible and may extend outside the node's bounds.
    #[default]
    Visible,
    /// Overflowing content is clipped to the node's bounds.
    Hidden,
}

impl Overflow {
    pub(crate) fn to_taffy(self) -> taffy::Overflow {
        match self {
            Self::Visible => taffy::Overflow::Visible,
            Self::Hidden => taffy::Overflow::Hidden,
        }
    }
}
