mod capability;
mod options;
mod read;
#[cfg(feature = "schemars")]
mod schema;
mod write;

pub(crate) use capability::Capability;
pub(crate) use read::NodeSeed;
#[cfg(feature = "schemars")]
pub(crate) use schema::NodeTree;
pub(crate) use write::write_nodes;

use crate::{
    json::TYPE,
    layout::NodeKind,
    primitives::{
        Display,
        FlexDirection,
    },
};
use serde::{
    Deserialize,
    Serialize,
};

const CHILDREN: &str = "children";
const CONTENT: &str = "content";
const DATA: &str = "data";
const DISPLAY: &str = "display";
const FLEX_DIRECTION: &str = "flex_direction";
const HIDDEN: &str = "hidden";
const INTRINSIC_SIZE: &str = "intrinsic_size";
const REVERSED: &str = "reversed";
const SCHEMA: &str = "$schema";
const SOURCE: &str = "source";

#[derive(Debug, Clone, Copy, PartialEq, strum::Display, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schemars", derive(strum::VariantArray))]
enum NodeType {
    Block,
    Flex,
    Column,
    Row,
    #[cfg(feature = "grid")]
    Grid,
    Text,
    Image,
    Path,
}

impl From<&NodeKind> for NodeType {
    fn from(kind: &NodeKind) -> Self {
        match kind {
            NodeKind::Block => Self::Block,
            NodeKind::Flex => Self::Flex,
            NodeKind::Column => Self::Column,
            NodeKind::Row => Self::Row,
            #[cfg(feature = "grid")]
            NodeKind::Grid => Self::Grid,
            NodeKind::Text(_) => Self::Text,
            NodeKind::Image(_) => Self::Image,
            NodeKind::Path(_) => Self::Path,
        }
    }
}

impl NodeType {
    /// Returns the display mode that the builder of the node sets.
    fn display(self) -> Display {
        match self {
            Self::Block => Display::Block,
            #[cfg(feature = "grid")]
            Self::Grid => Display::Grid,
            _ => Display::Flex,
        }
    }

    /// Returns the flex direction that the builder of the node sets.
    fn flex_direction(self) -> FlexDirection {
        match self {
            Self::Column => FlexDirection::Column,
            _ => FlexDirection::Row,
        }
    }

    /// Returns the keys without a default.
    fn required(self) -> &'static [&'static str] {
        match self {
            Self::Text => &[CONTENT],
            Self::Image => &[SOURCE],
            Self::Path => &[DATA],
            _ => &[],
        }
    }

    fn is_container(self) -> bool {
        !matches!(self, Self::Text | Self::Image | Self::Path)
    }

    /// Returns `true` if the node has a key.
    fn has_key(self, key: &str) -> bool {
        match key {
            TYPE | SCHEMA => true,
            CHILDREN => self.is_container(),
            _ => Capability::of(key).is_some_and(|capability| self.has(capability)),
        }
    }

    /// Returns `true` if the builder of the node has the methods of a
    /// capability.
    fn has(self, capability: Capability) -> bool {
        match capability {
            Capability::Blending
            | Capability::Dimensions
            | Capability::FilterEffects
            | Capability::Margin
            | Capability::Opacity
            | Capability::Positioning
            | Capability::SelfAlignment
            | Capability::Transformation
            | Capability::Visibility => true,
            Capability::Clipping
            | Capability::ContainerAlignment
            | Capability::Gap
            | Capability::Padding => self.is_container(),
            Capability::AspectRatio | Capability::Border | Capability::RoundedCorners => {
                self.is_container() || self == Self::Image
            }
            Capability::TextStyle => self.is_container() || self == Self::Text,
            Capability::Background => self != Self::Path,
            Capability::FlexContainer => {
                matches!(self, Self::Block | Self::Flex | Self::Column | Self::Row)
            }
            Capability::Direction => matches!(self, Self::Block | Self::Flex),
            #[cfg(feature = "grid")]
            Capability::GridContainer => matches!(self, Self::Block | Self::Grid),
            Capability::Block => self == Self::Block,
            Capability::Text => self == Self::Text,
            Capability::Image => self == Self::Image,
            Capability::Path => self == Self::Path,
        }
    }
}
