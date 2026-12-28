use crate::{
    attributes::CornerRadius,
    filters::Filter,
    macros::node_properties,
    primitives::{
        BlendMode,
        BorderStyle,
        PaintStack,
        Transform,
    },
};
use smart_default::SmartDefault;
use strict_num::NormalizedF32;

/// The visual appearance of a node.
#[derive(Debug, Clone, PartialEq, SmartDefault)]
pub(crate) struct Appearance {
    pub(crate) background: PaintStack,
    pub(crate) blend_mode: BlendMode,
    pub(crate) border: PaintStack,
    pub(crate) border_style: BorderStyle,
    pub(crate) corner_radius: CornerRadius,
    pub(crate) transform: Transform,
    #[default(true)]
    pub(crate) visible: bool,
    #[default(NormalizedF32::ONE)]
    pub(crate) opacity: NormalizedF32,
    pub(crate) filter: Filter,
    pub(crate) backdrop_filter: Filter,
}

node_properties!(Appearance {
    Background {
        /// The background or a list of backgrounds from bottom to top.
        "background" => [background],
        input {
            /// The same as `background`.
            "bg" => [background],
        }
    }
    Border {
        /// The paint of the border or a list of paints from bottom to top.
        "border" => [border],
        /// The style of the border.
        "border_style" => [border_style],
    }
    RoundedCorners {
        /// The radius of all corners clockwise from the top left.
        "corner_radius" => [
            corner_radius.top_left,
            corner_radius.top_right,
            corner_radius.bottom_right,
            corner_radius.bottom_left
        ],
        input {
            /// The radius of the top left corner.
            "corner_top_left_radius" => [corner_radius.top_left],
            /// The radius of the top right corner.
            "corner_top_right_radius" => [corner_radius.top_right],
            /// The radius of the bottom right corner.
            "corner_bottom_right_radius" => [corner_radius.bottom_right],
            /// The radius of the bottom left corner.
            "corner_bottom_left_radius" => [corner_radius.bottom_left],
        }
    }
    Transformation {
        /// The transform or a list of transforms applied in order.
        "transform" => [transform],
    }
    Visibility {
        /// Whether the node is drawn (still takes up space).
        "visible" => [visible],
    }
    Opacity {
        /// The opacity of the node.
        "opacity" => [opacity] as Number,
    }
    Blending {
        /// How the node is blended with the content behind it.
        "blend_mode" => [blend_mode],
    }
    FilterEffects {
        /// The filter for the node or a list of filters applied in order.
        "fx" => [filter],
        /// The filter of the content behind the node.
        "backdrop_fx" => [backdrop_filter],
    }
});
