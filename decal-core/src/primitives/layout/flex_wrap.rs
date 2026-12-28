/// Controls whether flex wrap behavior.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum FlexWrap {
    /// Items will not wrap, even if they overflow the container.
    NoWrap,
    /// Allows items to wrap.
    Wrap,
    /// Allows items to wrap in the reverse direction.
    WrapReverse,
}

impl FlexWrap {
    #[inline]
    pub(crate) fn to_taffy(self) -> taffy::FlexWrap {
        match self {
            Self::NoWrap => taffy::FlexWrap::NoWrap,
            Self::Wrap => taffy::FlexWrap::Wrap,
            Self::WrapReverse => taffy::FlexWrap::WrapReverse,
        }
    }
}
