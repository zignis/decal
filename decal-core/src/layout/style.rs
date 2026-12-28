use crate::primitives::{
    AlignContent,
    AlignItems,
    AlignSelf,
    Display,
    FlexDirection,
    FlexWrap,
    JustifyContent,
    Length,
    LengthPercentage,
    Overflow,
    Point,
    Position,
    Rect,
    Size,
};
#[cfg(feature = "grid")]
use crate::{
    layout::{
        TemplateTrack,
        TrackSize,
        to_taffy_tracks,
    },
    primitives::{
        JustifyItems,
        JustifySelf,
    },
};
use smart_default::SmartDefault;
#[cfg(feature = "grid")]
use taffy::{
    GridAutoFlow,
    GridPlacement,
    GridTemplateArea,
    GridTemplateAreas,
    Line,
};

/// The layout properties of a node.
///
/// # Why
/// Mirrors the parts of [`taffy::Style`] that decal sets. Taffy stores its
/// lengths as raw pointers internally which cannot be sent between threads;
/// therefore lengths are kept in decal types and converted once per render.
#[derive(Debug, Clone, PartialEq, SmartDefault)]
pub(crate) struct LayoutStyle {
    #[default(Display::Flex)]
    pub(crate) display: Display,
    pub(crate) position: Position,
    pub(crate) overflow: Point<Overflow>,
    #[default(AUTO_SIZE)]
    pub(crate) size: Size<Length>,
    #[default(AUTO_SIZE)]
    pub(crate) min_size: Size<Length>,
    #[default(AUTO_SIZE)]
    pub(crate) max_size: Size<Length>,
    pub(crate) aspect_ratio: Option<f32>,
    pub(crate) margin: Rect<Length>,
    pub(crate) padding: Rect<LengthPercentage>,
    pub(crate) border: Rect<LengthPercentage>,
    pub(crate) gap: Size<LengthPercentage>,
    pub(crate) align_items: Option<AlignItems>,
    pub(crate) align_self: Option<AlignSelf>,
    pub(crate) align_content: Option<AlignContent>,
    pub(crate) justify_content: Option<JustifyContent>,
    pub(crate) flex_direction: FlexDirection,
    #[default(FlexWrap::NoWrap)]
    pub(crate) flex_wrap: FlexWrap,
    #[default(Length::auto())]
    pub(crate) flex_basis: Length,
    pub(crate) flex_grow: f32,
    #[default(1.0)]
    pub(crate) flex_shrink: f32,
    #[cfg(feature = "grid")]
    pub(crate) justify_items: Option<JustifyItems>,
    #[cfg(feature = "grid")]
    pub(crate) justify_self: Option<JustifySelf>,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_rows: Vec<TemplateTrack>,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_columns: Vec<TemplateTrack>,
    #[cfg(feature = "grid")]
    pub(crate) grid_auto_rows: Vec<TrackSize>,
    #[cfg(feature = "grid")]
    pub(crate) grid_auto_columns: Vec<TrackSize>,
    #[cfg(feature = "grid")]
    pub(crate) grid_auto_flow: GridAutoFlow,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_areas: Vec<GridTemplateArea<String>>,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_column_names: Vec<Vec<String>>,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_row_names: Vec<Vec<String>>,
    #[cfg(feature = "grid")]
    pub(crate) grid_row: Line<GridPlacement<String>>,
    #[cfg(feature = "grid")]
    pub(crate) grid_column: Line<GridPlacement<String>>,
}

/// A size with both sides set to auto.
pub(crate) const AUTO_SIZE: Size<Length> = Size {
    width: Length::auto(),
    height: Length::auto(),
};

impl LayoutStyle {
    /// Reverses or restores the flex direction.
    pub(crate) fn set_reversed(&mut self, reverse: bool) {
        let is_row = matches!(
            self.flex_direction,
            FlexDirection::Row | FlexDirection::RowReverse
        );

        self.flex_direction = match (is_row, reverse) {
            (true, false) => FlexDirection::Row,
            (true, true) => FlexDirection::RowReverse,
            (false, false) => FlexDirection::Column,
            (false, true) => FlexDirection::ColumnReverse,
        };
    }

    /// Returns the taffy style of the node.
    pub(crate) fn to_taffy(&self) -> taffy::Style {
        taffy::Style {
            display: self.display.into(),
            position: self.position.into(),
            overflow: self.overflow.into(),
            size: self.size.into(),
            min_size: self.min_size.into(),
            max_size: self.max_size.into(),
            aspect_ratio: self.aspect_ratio,
            margin: self.margin.into(),
            padding: self.padding.into(),
            border: self.border.into(),
            gap: self.gap.into(),
            align_items: self.align_items.map(Into::into).unwrap_or_default(),
            align_self: self.align_self.map(Into::into),
            align_content: self.align_content.map(Into::into).unwrap_or_default(),
            justify_content: self.justify_content.map(Into::into).unwrap_or_default(),
            flex_direction: self.flex_direction.into(),
            flex_wrap: self.flex_wrap.into(),
            flex_basis: self.flex_basis.into(),
            flex_grow: self.flex_grow,
            flex_shrink: self.flex_shrink,
            #[cfg(feature = "grid")]
            justify_items: self.justify_items.map(Into::into).unwrap_or_default(),
            #[cfg(feature = "grid")]
            justify_self: self.justify_self.map(Into::into),
            #[cfg(feature = "grid")]
            grid_template_rows: to_taffy_tracks(&self.grid_template_rows),
            #[cfg(feature = "grid")]
            grid_template_columns: to_taffy_tracks(&self.grid_template_columns),
            #[cfg(feature = "grid")]
            grid_auto_rows: to_taffy_tracks(&self.grid_auto_rows),
            #[cfg(feature = "grid")]
            grid_auto_columns: to_taffy_tracks(&self.grid_auto_columns),
            #[cfg(feature = "grid")]
            grid_auto_flow: self.grid_auto_flow,
            #[cfg(feature = "grid")]
            grid_template_areas: to_taffy_areas(&self.grid_template_areas),
            #[cfg(feature = "grid")]
            grid_template_column_names: self.grid_template_column_names.clone(),
            #[cfg(feature = "grid")]
            grid_template_row_names: self.grid_template_row_names.clone(),
            #[cfg(feature = "grid")]
            grid_row: self.grid_row.clone(),
            #[cfg(feature = "grid")]
            grid_column: self.grid_column.clone(),
            ..taffy::Style::default()
        }
    }
}

/// Returns the areas with the size of the grid that they need.
#[cfg(feature = "grid")]
fn to_taffy_areas(areas: &[GridTemplateArea<String>]) -> Option<GridTemplateAreas<String>> {
    let last_row_line = areas.iter().map(|area| area.row_end).max()?;
    let last_column_line = areas.iter().map(|area| area.column_end).max()?;

    Some(GridTemplateAreas {
        areas: areas.to_vec(),
        // lines are also after the last track
        row_count: last_row_line.saturating_sub(1),
        column_count: last_column_line.saturating_sub(1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_taffy() {
        let expected = taffy::Style {
            position: taffy::Position::Relative,
            ..taffy::Style::default()
        };

        assert_eq!(LayoutStyle::default().to_taffy(), expected);
    }
}
