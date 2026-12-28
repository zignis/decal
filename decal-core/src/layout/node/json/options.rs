use super::NodeType;
use crate::{
    builders::TextSpan,
    layout::{
        ImageMeta,
        Node,
        NodeKind,
        PathMeta,
        TextMeta,
    },
    macros::node_properties,
    primitives::{
        Display,
        FlexDirection,
        Length,
        LengthInner,
        PathData,
        Size,
    },
    svg::{
        IntoResources,
        Resource,
    },
};
use serde::de::Error;

const NO_IMAGE_SIZE: &str = "`image` needs a `width` and `height` in pixels or an `intrinsic_size`";

/// The properties of a node that depend on its type.
#[derive(Default)]
pub(super) struct NodeOptions {
    pub(super) text: TextMeta,
    pub(super) image: ImageMeta,
    pub(super) path: PathMeta,
    content: Vec<TextSpan>,
    data: PathData,
    display: Option<Display>,
    flex_direction: Option<FlexDirection>,
    hidden: bool,
    intrinsic_width: Option<f32>,
    intrinsic_height: Option<f32>,
    reversed: Option<bool>,
}

node_properties!(NodeOptions requires ["content", "data"] {
    Block {
        input {
            /// How the children of the node are laid out.
            "display" => [display],
        }
    }
    Direction {
        input {
            /// The direction in which the children are laid out.
            "flex_direction" => [flex_direction],
        }
    }
    FlexContainer {
        input {
            /// Whether the children are laid out in the opposite direction.
            "reversed" => [reversed],
        }
    }
    Visibility {
        input {
            /// Whether the node is removed from the layout.
            "hidden" => [hidden],
        }
    }
    Text {
        input {
            /// The text or a list of spans with their own style.
            "content" => [content] as List,
        }
    }
    Image {
        input {
            /// The width and height of the image itself. The default is the size of the node.
            "intrinsic_size" => [intrinsic_width, intrinsic_height] as Number,
        }
    }
    Path {
        input {
            /// The commands of the SVG path or the points of a line or a polygon.
            "data" => [data],
        }
    }
});

impl NodeOptions {
    /// Turns the node into a node of the given type.
    pub(super) fn apply<E>(self, node_type: NodeType, node: &mut Node) -> Result<(), E>
    where
        E: Error,
    {
        let style = &mut node.style;

        style.display = if self.hidden {
            Display::None
        } else {
            self.display.unwrap_or(node_type.display())
        };

        style.flex_direction = self.flex_direction.unwrap_or(node_type.flex_direction());

        if let Some(is_reversed) = self.reversed {
            style.set_reversed(is_reversed);
        }

        node.kind = match node_type {
            NodeType::Block => NodeKind::Block,
            NodeType::Flex => NodeKind::Flex,
            NodeType::Column => NodeKind::Column,
            NodeType::Row => NodeKind::Row,
            #[cfg(feature = "grid")]
            NodeType::Grid => NodeKind::Grid,

            NodeType::Text => NodeKind::Text(Box::new(TextMeta {
                spans: self.content,
                ..self.text
            })),

            NodeType::Image => {
                let intrinsic_size = match (self.intrinsic_width, self.intrinsic_height) {
                    (Some(width), Some(height)) => Some([width, height]),
                    _ => fixed_size(style.size),
                };
                let [width, height] = intrinsic_size.ok_or_else(|| E::custom(NO_IMAGE_SIZE))?;

                NodeKind::Image(ImageMeta {
                    width,
                    height,
                    ..self.image
                })
            }

            NodeType::Path => {
                let geometry = PathMeta::new(self.data);

                NodeKind::Path(Box::new(PathMeta {
                    path: geometry.path,
                    bounds: geometry.bounds,
                    ..self.path
                }))
            }
        };

        node.resources = resources(node);

        Ok(())
    }
}

/// Returns the size in pixels or [`None`] if it depends on the layout.
pub(super) fn fixed_size(size: Size<Length>) -> Option<[f32; 2]> {
    let units = |length: Length| match length.0 {
        LengthInner::Zero => Some(0.0),
        LengthInner::Absolute(value) => Some(value.get()),
        LengthInner::Auto | LengthInner::Percent(_) => None,
    };

    Some([units(size.width)?, units(size.height)?])
}

/// Returns the resources that a node uses.
fn resources(node: &Node) -> Vec<Resource> {
    let visual = &node.visual;
    let mut resources = visual.background.clone().into_resources();
    resources.extend(visual.border.clone().into_resources());
    resources.extend(visual.filter.clone().into_resources());

    let mut paints = Vec::new();
    paints.extend(&node.typography.color);

    match &node.kind {
        NodeKind::Text(meta) => {
            resources.extend(meta.stencil.paint.clone().into_resources());
            for span in &meta.spans {
                paints.extend(&span.typography.color);
            }
        }

        NodeKind::Path(meta) => paints.extend([&meta.fill, &meta.stroke]),

        _ => {}
    }

    for paint in paints {
        resources.extend(paint.clone().into_resources());
    }

    resources
}
