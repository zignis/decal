/// Controls how child nodes are aligned within a container.
///
/// - For flexbox, this aligns items along the cross axis.
/// - For grid, this aligns items along the block axis.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum AlignItems {
    /// Items are packed toward the start of the axis.
    Start,
    /// Items are packed toward the end of the axis.
    End,
    /// Items are packed toward the flex-relative start of the axis.
    ///
    /// For flex containers with reversed directions (`row-reverse` or
    /// `column-reverse`), this is equivalent to [`End`]. Otherwise, it behaves
    /// the same as [`Start`].
    ///
    /// [`End`]: Self::End
    /// [`Start`]: Self::Start
    FlexStart,
    /// Items are packed toward the flex-relative end of the axis.
    ///
    /// For flex containers with reversed directions, this is equivalent to
    /// [`Start`]. Otherwise, it behaves the same as [`End`].
    ///
    /// [`End`]: Self::End
    /// [`Start`]: Self::Start
    FlexEnd,
    /// Items are centered along the axis.
    Center,
    /// Items are aligned such that their text baselines line up.
    Baseline,
    /// Items stretch to fill the available space.
    Stretch,
}

/// Controls how space is distributed between and around child nodes.
///
/// - For flexbox, this aligns content along the cross axis.
/// - For grid, this aligns content along the block axis.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum AlignContent {
    /// Items are packed toward the start of the axis.
    Start,
    /// Items are packed toward the end of the axis.
    End,
    /// Items are packed toward the flex-relative start of the axis.
    ///
    /// For reversed flex directions, this behaves like [`End`].
    ///
    /// [`End`]: Self::End
    FlexStart,
    /// Items are packed toward the flex-relative end of the axis.
    ///
    /// For reversed flex directions, this behaves like [`Start`].
    ///
    /// [`Start`]: Self::Start
    FlexEnd,
    /// Items are centered along the axis.
    Center,
    /// Items stretch to fill the available space.
    Stretch,
    /// Items are evenly distributed with no space at the edges.
    SpaceBetween,
    /// Items are evenly distributed with equal space around each item.
    SpaceEvenly,
    /// Items are evenly distributed with half-sized space at the edges.
    SpaceAround,
}

/// Controls how space is distributed along the main axis in flexbox or the
/// inline axis in grid.
///
/// Alias of [`AlignContent`].
pub type JustifyContent = AlignContent;

/// Controls how child nodes are aligned along the inline axis in grid.
///
/// This does not apply to flexbox and is ignored on flex containers.
///
/// Alias of [`AlignItems`].
pub type JustifyItems = AlignItems;

/// Controls alignment of an individual node along the cross or block axis.
///
/// This overrides the parent container's [`AlignItems`] value.
///
/// Alias of [`AlignItems`].
pub type AlignSelf = AlignItems;

/// Controls alignment of an individual node along the inline axis.
///
/// This overrides the parent container's [`JustifyItems`] value and does not
/// apply to flexbox.
///
/// Alias of [`AlignItems`].
pub type JustifySelf = AlignItems;

impl From<AlignItems> for taffy::AlignItems {
    #[inline]
    fn from(alignment: AlignItems) -> Self {
        match alignment {
            AlignItems::Start => taffy::AlignItems::START,
            AlignItems::End => taffy::AlignItems::END,
            AlignItems::FlexStart => taffy::AlignItems::FLEX_START,
            AlignItems::FlexEnd => taffy::AlignItems::FLEX_END,
            AlignItems::Center => taffy::AlignItems::CENTER,
            AlignItems::Baseline => taffy::AlignItems::BASELINE,
            AlignItems::Stretch => taffy::AlignItems::STRETCH,
        }
    }
}

impl From<AlignContent> for taffy::AlignContent {
    #[inline]
    fn from(alignment: AlignContent) -> Self {
        match alignment {
            AlignContent::Start => taffy::AlignContent::START,
            AlignContent::End => taffy::AlignContent::END,
            AlignContent::FlexStart => taffy::AlignContent::FLEX_START,
            AlignContent::FlexEnd => taffy::AlignContent::FLEX_END,
            AlignContent::Center => taffy::AlignContent::CENTER,
            AlignContent::Stretch => taffy::AlignContent::STRETCH,
            AlignContent::SpaceBetween => taffy::AlignContent::SPACE_BETWEEN,
            AlignContent::SpaceAround => taffy::AlignContent::SPACE_AROUND,
            AlignContent::SpaceEvenly => taffy::AlignContent::SPACE_EVENLY,
        }
    }
}
