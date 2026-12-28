/// Controls how a node and its children participate in layout.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Display {
    /// Uses the block layout algorithm.
    #[default]
    Block,
    /// Uses the flexbox layout algorithm.
    Flex,
    /// Uses the CSS Grid layout algorithm.
    #[cfg(feature = "grid")]
    Grid,
    /// Hides the node.
    None,
}

impl Display {
    pub(crate) fn to_taffy(self) -> taffy::Display {
        match self {
            Self::Block => taffy::Display::Block,
            Self::Flex => taffy::Display::Flex,
            #[cfg(feature = "grid")]
            Self::Grid => taffy::Display::Grid,
            Self::None => taffy::Display::None,
        }
    }
}
