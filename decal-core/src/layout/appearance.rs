use crate::{
    attributes::CornerRadius,
    filters::Filter,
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
