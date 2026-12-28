use super::options::NodeOptions;
use crate::layout::{
    Appearance,
    ImageMeta,
    LayoutStyle,
    PathMeta,
    TextMeta,
    Typography,
};

/// A group of properties that a node has or not.
#[derive(Clone, Copy)]
pub(crate) enum Capability {
    AspectRatio,
    Background,
    Blending,
    Block,
    Border,
    Clipping,
    ContainerAlignment,
    Dimensions,
    Direction,
    FilterEffects,
    FlexContainer,
    Gap,
    #[cfg(feature = "grid")]
    GridContainer,
    Image,
    Margin,
    Opacity,
    Padding,
    Path,
    Positioning,
    RoundedCorners,
    SelfAlignment,
    Text,
    TextStyle,
    Transformation,
    Visibility,
}

impl Capability {
    /// Returns the capability with a key or [`None`] if no node has it.
    pub(super) fn of(key: &str) -> Option<Self> {
        LayoutStyle::capability(key)
            .or_else(|| Appearance::capability(key))
            .or_else(|| Typography::capability(key))
            .or_else(|| TextMeta::capability(key))
            .or_else(|| ImageMeta::capability(key))
            .or_else(|| PathMeta::capability(key))
            .or_else(|| NodeOptions::capability(key))
    }
}
