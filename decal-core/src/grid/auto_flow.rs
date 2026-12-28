/// Controls how children without a position are placed in a grid.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum GridAutoFlow {
    /// Fills one row after another.
    #[default]
    Row,
    /// Fills one column after another.
    Column,
    /// Fills one row after another and gaps in earlier rows.
    RowDense,
    /// Fills one column after another and gaps in earlier columns.
    ColumnDense,
}

impl GridAutoFlow {
    pub(crate) fn to_taffy(self) -> taffy::GridAutoFlow {
        match self {
            Self::Row => taffy::GridAutoFlow::Row,
            Self::Column => taffy::GridAutoFlow::Column,
            Self::RowDense => taffy::GridAutoFlow::RowDense,
            Self::ColumnDense => taffy::GridAutoFlow::ColumnDense,
        }
    }
}
