use super::Drawable;
use crate::primitives::JustifyItems;
use taffy::style::{
    GridAutoFlow,
    GridTemplateArea,
    GridTemplateComponent,
    TrackSizingFunction,
};

/// Capability for configuring grid container behavior on a node.
pub trait GridContainer: Drawable {
    /// Sets the track sizing functions (heights) of the grid rows.
    fn grid_template_rows(mut self, value: Vec<GridTemplateComponent<String>>) -> Self {
        self.style_mut().grid_template_rows = value.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the track sizing functions (widths) of the grid columns.
    fn grid_template_columns(mut self, value: Vec<GridTemplateComponent<String>>) -> Self {
        self.style_mut().grid_template_columns = value.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the size of implicitly created grid rows.
    fn grid_auto_rows(mut self, value: Vec<TrackSizingFunction>) -> Self {
        self.style_mut().grid_auto_rows = value.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the size of implicitly created grid columns.
    fn grid_auto_columns(mut self, value: Vec<TrackSizingFunction>) -> Self {
        self.style_mut().grid_auto_columns = value.into_iter().map(Into::into).collect();
        self
    }

    /// Sets how auto-placed items are inserted into the grid.
    fn grid_auto_flow(mut self, value: GridAutoFlow) -> Self {
        self.style_mut().grid_auto_flow = value;
        self
    }

    /// Sets the rectangular grid template areas.
    fn grid_template_areas(mut self, value: Vec<GridTemplateArea<String>>) -> Self {
        self.style_mut().grid_template_areas = value;
        self
    }

    /// Sets the named grid lines between columns.
    fn grid_template_column_names(mut self, value: Vec<Vec<String>>) -> Self {
        self.style_mut().grid_template_column_names = value;
        self
    }

    /// Sets the named grid lines between rows.
    fn grid_template_row_names(mut self, value: Vec<Vec<String>>) -> Self {
        self.style_mut().grid_template_row_names = value;
        self
    }

    /// Sets how grid items are aligned along the inline axis within their grid
    /// areas.
    fn justify_items<T>(mut self, value: T) -> Self
    where
        T: Into<Option<JustifyItems>>,
    {
        self.style_mut().justify_items = value.into().map(Into::into);
        self
    }
}
