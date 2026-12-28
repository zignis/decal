/// The direction of the main axis in a flex layout.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum FlexDirection {
    /// Lays out items horizontally from left to right.
    #[default]
    Row,
    /// Lays out items vertically from top to bottom.
    Column,
    /// Lays out items horizontally from right to left.
    RowReverse,
    /// Lays out items vertically from bottom to top.
    ColumnReverse,
}

impl From<FlexDirection> for taffy::FlexDirection {
    fn from(direction: FlexDirection) -> Self {
        match direction {
            FlexDirection::Row => taffy::FlexDirection::Row,
            FlexDirection::Column => taffy::FlexDirection::Column,
            FlexDirection::RowReverse => taffy::FlexDirection::RowReverse,
            FlexDirection::ColumnReverse => taffy::FlexDirection::ColumnReverse,
        }
    }
}
