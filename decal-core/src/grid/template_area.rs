#[cfg(feature = "serde")]
use crate::json::read_strict;

/// A named area of a grid. The rows and columns are the numbers of grid lines.
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields, expecting = "an area object")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct GridTemplateArea {
    /// The name of the area.
    pub name: String,
    /// The line at the top of the area.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "read_strict"))]
    pub row_start: u16,
    /// The line at the bottom of the area.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "read_strict"))]
    pub row_end: u16,
    /// The line on the left of the area.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "read_strict"))]
    pub column_start: u16,
    /// The line on the right of the area.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "read_strict"))]
    pub column_end: u16,
}

impl GridTemplateArea {
    pub(crate) fn to_taffy(&self) -> taffy::GridTemplateArea<String> {
        taffy::GridTemplateArea {
            name: self.name.clone(),
            row_start: self.row_start,
            row_end: self.row_end,
            column_start: self.column_start,
            column_end: self.column_end,
        }
    }
}
