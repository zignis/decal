#[cfg(feature = "serde")]
use crate::json::read_pair;

/// The start or the end of a node in a grid.
#[derive(Debug, Clone, Eq, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum GridPlacement {
    /// The next free position.
    #[default]
    Auto,
    /// The number of a grid line. Negative numbers count from the end.
    Line(i16),
    /// The number of rows or columns that the node covers.
    Span(u16),
    /// The name of a grid line and which of the lines with this name.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "read_pair"))]
    NamedLine(String, i16),
    /// The node ends at a line with a name. The number is how many lines with
    /// this name it covers.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "read_pair"))]
    NamedSpan(String, u16),
}

impl GridPlacement {
    fn to_taffy(&self) -> taffy::GridPlacement<String> {
        match self {
            Self::Auto => taffy::GridPlacement::Auto,
            Self::Line(idx) => taffy::GridPlacement::Line((*idx).into()),
            Self::Span(tracks) => taffy::GridPlacement::Span(*tracks),
            Self::NamedLine(name, idx) => taffy::GridPlacement::NamedLine(name.clone(), *idx),
            Self::NamedSpan(name, lines) => taffy::GridPlacement::NamedSpan(name.clone(), *lines),
        }
    }
}

/// The start and the end of a node along an axis of a grid.
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct Line {
    /// The start of the node.
    pub start: GridPlacement,
    /// The end of the node.
    pub end: GridPlacement,
}

impl Line {
    pub(crate) fn to_taffy(&self) -> taffy::Line<taffy::GridPlacement<String>> {
        taffy::Line {
            start: self.start.to_taffy(),
            end: self.end.to_taffy(),
        }
    }
}

impl From<GridPlacement> for Line {
    fn from(start: GridPlacement) -> Self {
        Self {
            start,
            end: GridPlacement::Auto,
        }
    }
}

/// Places a node at the grid line with a number. Negative numbers count from
/// the end.
#[must_use]
pub fn line<T>(idx: i16) -> T
where
    T: From<GridPlacement>,
{
    GridPlacement::Line(idx).into()
}

/// Places a node across a number of rows or columns.
#[must_use]
pub fn span<T>(tracks: u16) -> T
where
    T: From<GridPlacement>,
{
    GridPlacement::Span(tracks).into()
}

#[cfg(feature = "serde")]
mod json {
    use super::{
        GridPlacement,
        Line,
    };
    use crate::json::{
        read_values,
        schema::impl_schema,
        write_list,
    };
    use serde::{
        Deserialize,
        Deserializer,
        Serialize,
        Serializer,
    };

    impl Serialize for Line {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            if self.end == GridPlacement::Auto {
                self.start.serialize(serializer)
            } else {
                write_list(&[&self.start, &self.end], serializer)
            }
        }
    }

    impl<'de> Deserialize<'de> for Line {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let mut placements = read_values::<_, GridPlacement, 2>(deserializer)?.into_iter();
            Ok(Self {
                start: placements.next().unwrap_or_default(),
                end: placements.next().unwrap_or_default(),
            })
        }
    }

    impl_schema!(inline [] Line, |generator| {
        generator.subschema_for::<crate::json::Shorthand<GridPlacement, 2>>()
    });
}
