use crate::{
    layout::{
        Appearance,
        LayoutStyle,
        Typography,
    },
    svg::Resource,
};

/// State shared by node builders.
#[derive(Debug, Clone, Default)]
pub(crate) struct NodeData {
    pub(crate) style: LayoutStyle,
    pub(crate) visual: Appearance,
    pub(crate) typography: Typography,
    pub(crate) resources: Vec<Resource>,
    /// whether the node is hidden. This is kKept apart from `style.display` and
    /// only turned into `Display::None` when the node is built; so showing the
    /// node again restores the display it had before.
    pub(crate) hidden: bool,
}

impl NodeData {
    /// Creates node data with the given layout style.
    pub(crate) fn with_style(style: LayoutStyle) -> Self {
        Self {
            style,
            ..Default::default()
        }
    }
}
