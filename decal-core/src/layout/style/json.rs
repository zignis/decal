use crate::json::{
    List,
    Pair,
    read_strict,
    read_values,
    schema::impl_schema,
    write_list,
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::Error,
};
use taffy::{
    GridAutoFlow,
    GridPlacement,
    GridTemplateArea,
    Line,
};

/// How children without a position are placed in a grid.
#[derive(Serialize, Deserialize)]
#[serde(remote = "GridAutoFlow", rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
enum GridAutoFlowDef {
    /// Fills one row after another.
    Row,
    /// Fills one column after another.
    Column,
    /// Fills one row after another and gaps in earlier rows.
    RowDense,
    /// Fills one column after another and gaps in earlier columns.
    ColumnDense,
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
pub(crate) struct AutoFlow(#[serde(with = "GridAutoFlowDef")] pub(crate) GridAutoFlow);

/// A named area of a grid. The rows and columns are the numbers of grid lines.
#[derive(Serialize, Deserialize)]
#[serde(
    remote = "GridTemplateArea<String>",
    deny_unknown_fields,
    expecting = "an area object"
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
struct GridTemplateAreaDef {
    /// The name of the area.
    name: String,
    /// The line at the top of the area.
    #[serde(deserialize_with = "read_strict")]
    row_start: u16,
    /// The line at the bottom of the area.
    #[serde(deserialize_with = "read_strict")]
    row_end: u16,
    /// The line on the left of the area.
    #[serde(deserialize_with = "read_strict")]
    column_start: u16,
    /// The line on the right of the area.
    #[serde(deserialize_with = "read_strict")]
    column_end: u16,
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
struct Area(#[serde(with = "GridTemplateAreaDef")] GridTemplateArea<String>);

/// The areas of a grid or a single area.
#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "List<Area>", into = "List<Area>")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
pub(crate) struct Areas(pub(crate) Vec<GridTemplateArea<String>>);

impl From<List<Area>> for Areas {
    fn from(List(areas): List<Area>) -> Self {
        Self(areas.into_iter().map(|Area(area)| area).collect())
    }
}

impl From<Areas> for List<Area> {
    fn from(Areas(areas): Areas) -> Self {
        Self(areas.into_iter().map(Area).collect())
    }
}

/// The start or the end of a node in a grid.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(
    feature = "schemars",
    derive(schemars::JsonSchema),
    schemars(rename = "GridPlacement")
)]
enum GridPlacementDef {
    /// The next free position.
    Auto,
    /// The number of a grid line. Negative numbers count from the end.
    Line(i16),
    /// The number of rows or columns that the node covers.
    Span(
        #[serde(deserialize_with = "read_span")]
        #[cfg_attr(feature = "schemars", schemars(range(min = 1)))]
        u16,
    ),
    /// The name of a grid line and which of the lines with this name.
    NamedLine(Pair<String, i16>),
    /// The node ends at a line with a name. The number is how many lines with
    /// this name it covers.
    NamedSpan(Pair<String, u16>),
}

fn read_span<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: Deserializer<'de>,
{
    match read_strict(deserializer)? {
        0 => Err(D::Error::custom("expected a span of at least 1, found 0")),
        span => Ok(span),
    }
}

impl From<GridPlacement<String>> for GridPlacementDef {
    fn from(placement: GridPlacement<String>) -> Self {
        match placement {
            GridPlacement::Auto => Self::Auto,
            GridPlacement::Line(line) => Self::Line(line.as_i16()),
            GridPlacement::Span(span) => Self::Span(span),
            GridPlacement::NamedLine(name, idx) => Self::NamedLine(Pair(name, idx)),
            GridPlacement::NamedSpan(name, span) => Self::NamedSpan(Pair(name, span)),
        }
    }
}

impl From<GridPlacementDef> for GridPlacement<String> {
    fn from(placement: GridPlacementDef) -> Self {
        match placement {
            GridPlacementDef::Auto => Self::Auto,
            GridPlacementDef::Line(line) => Self::Line(line.into()),
            GridPlacementDef::Span(span) => Self::Span(span),
            GridPlacementDef::NamedLine(Pair(name, idx)) => Self::NamedLine(name, idx),
            GridPlacementDef::NamedSpan(Pair(name, span)) => Self::NamedSpan(name, span),
        }
    }
}

/// The placement of a node on an axis as its start or a list with its start and
/// end.
pub(crate) struct Placements(pub(crate) Line<GridPlacement<String>>);

impl Serialize for Placements {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let Line { start, end } = self.0.clone();
        let mut placements = vec![GridPlacementDef::from(start)];

        if end != GridPlacement::Auto {
            placements.push(end.into());
        }

        write_list(&placements, serializer)
    }
}

impl<'de> Deserialize<'de> for Placements {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let placements = read_values::<_, GridPlacementDef, 2>(deserializer)?;
        let mut placements = placements.into_iter().map(GridPlacement::from);

        Ok(Self(Line {
            start: placements.next().unwrap_or_default(),
            end: placements.next().unwrap_or_default(),
        }))
    }
}

impl_schema!(inline [] Placements, |generator| {
    generator.subschema_for::<crate::json::Shorthand<GridPlacementDef, 2>>()
});
