#[cfg(feature = "serde")]
use crate::capabilities::Ratio;
#[cfg(feature = "grid")]
use crate::{
    grid::{
        GridAutoFlow,
        GridTemplateArea,
        Line,
        TemplateTrack,
        TrackSize,
    },
    primitives::{
        JustifyItems,
        JustifySelf,
    },
};
use crate::{
    macros::node_properties,
    primitives::{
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
    },
};
use smart_default::SmartDefault;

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
    pub(crate) grid_template_areas: Vec<GridTemplateArea>,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_column_names: Vec<Vec<String>>,
    #[cfg(feature = "grid")]
    pub(crate) grid_template_row_names: Vec<Vec<String>>,
    #[cfg(feature = "grid")]
    pub(crate) grid_row: Line,
    #[cfg(feature = "grid")]
    pub(crate) grid_column: Line,
}

node_properties!(LayoutStyle {
    Dimensions {
        /// The width of the node.
        "width" => [size.width],
        /// The height of the node.
        "height" => [size.height],
        /// The minimum width of the node.
        "min_width" => [min_size.width],
        /// The minimum height of the node.
        "min_height" => [min_size.height],
        /// The maximum width of the node.
        "max_width" => [max_size.width],
        /// The maximum height of the node.
        "max_height" => [max_size.height],
        input {
            /// The width and height of the node.
            "size" => [size.width, size.height],
            /// The minimum width and height of the node.
            "min_size" => [min_size.width, min_size.height],
            /// The maximum width and height of the node.
            "max_size" => [max_size.width, max_size.height],
        }
    }
    AspectRatio {
        /// The width of the node divided by its height.
        "aspect_ratio" => [aspect_ratio] as Ratio,
    }
    Positioning {
        /// How the node is positioned.
        "position" => [position],
    }
    Margin {
        /// The margin of all sides.
        "margin" => [margin.top, margin.right, margin.bottom, margin.left],
        input {
            /// The margin of the left and right side.
            "margin_x" => [margin.left, margin.right],
            /// The margin of the top and bottom side.
            "margin_y" => [margin.top, margin.bottom],
            /// The margin of the top side.
            "margin_top" => [margin.top],
            /// The margin of the right side.
            "margin_right" => [margin.right],
            /// The margin of the bottom side.
            "margin_bottom" => [margin.bottom],
            /// The margin of the left side.
            "margin_left" => [margin.left],
        }
    }
    Padding {
        /// The padding of all sides.
        "padding" => [padding.top, padding.right, padding.bottom, padding.left],
        input {
            /// The padding of the left and right side.
            "padding_x" => [padding.left, padding.right],
            /// The padding of the top and bottom side.
            "padding_y" => [padding.top, padding.bottom],
            /// The padding of the top side.
            "padding_top" => [padding.top],
            /// The padding of the right side.
            "padding_right" => [padding.right],
            /// The padding of the bottom side.
            "padding_bottom" => [padding.bottom],
            /// The padding of the left side.
            "padding_left" => [padding.left],
        }
    }
    Border {
        /// The border width of all sides.
        "border_width" => [border.top, border.right, border.bottom, border.left],
        input {
            /// The border width of the left and right side.
            "border_x_width" => [border.left, border.right],
            /// The border width of the top and bottom side.
            "border_y_width" => [border.top, border.bottom],
            /// The border width of the top side.
            "border_top_width" => [border.top],
            /// The border width of the right side.
            "border_right_width" => [border.right],
            /// The border width of the bottom side.
            "border_bottom_width" => [border.bottom],
            /// The border width of the left side.
            "border_left_width" => [border.left],
        }
    }
    Clipping {
        /// Whether children are clipped to the node.
        "overflow" => [overflow.x, overflow.y],
        input {
            /// Whether children are clipped on the horizontal axis.
            "overflow_x" => [overflow.x],
            /// Whether children are clipped on the vertical axis.
            "overflow_y" => [overflow.y],
        }
    }
    Gap {
        /// The horizontal and vertical gap between the children.
        "gap" => [gap.width, gap.height],
    }
    ContainerAlignment {
        /// How the children are aligned along the cross axis.
        "align_items" => [align_items],
        /// How the lines of children are aligned along the cross axis.
        "align_content" => [align_content],
        /// How the children are distributed along the main axis.
        "justify_content" => [justify_content],
    }
    FlexContainer {
        /// Whether the children wrap onto multiple lines.
        "flex_wrap" => [flex_wrap],
    }
    SelfAlignment {
        /// How the node is aligned along the cross axis of its parent.
        "align_self" => [align_self],
        /// The size of the node along the main axis before it grows or
        /// shrinks.
        "flex_basis" => [flex_basis],
        /// The share of the free space that the node takes up.
        "flex_grow" => [flex_grow] as Number,
        /// How much the node shrinks if there is not enough space.
        "flex_shrink" => [flex_shrink] as Number,
        /// How the node is aligned along the inline axis of its grid area.
        #[cfg(feature = "grid")]
        "justify_self" => [justify_self],
        /// The start of the node in the rows of a grid or its start and
        /// end.
        #[cfg(feature = "grid")]
        "grid_row" => [grid_row],
        /// The start of the node in the columns of a grid or its start and
        /// end.
        #[cfg(feature = "grid")]
        "grid_column" => [grid_column],
    }
    GridContainer {
        /// The heights of the rows.
        #[cfg(feature = "grid")]
        "grid_template_rows" => [grid_template_rows] as List,
        /// The widths of the columns.
        #[cfg(feature = "grid")]
        "grid_template_columns" => [grid_template_columns] as List,
        /// The heights of the rows that are not in the template.
        #[cfg(feature = "grid")]
        "grid_auto_rows" => [grid_auto_rows] as List,
        /// The widths of the columns that are not in the template.
        #[cfg(feature = "grid")]
        "grid_auto_columns" => [grid_auto_columns] as List,
        /// How children without a position are placed in the grid.
        #[cfg(feature = "grid")]
        "grid_auto_flow" => [grid_auto_flow],
        /// The named areas of the grid.
        #[cfg(feature = "grid")]
        "grid_template_areas" => [grid_template_areas] as List,
        /// The names of the lines between the columns.
        #[cfg(feature = "grid")]
        "grid_template_column_names" => [grid_template_column_names],
        /// The names of the lines between the rows.
        #[cfg(feature = "grid")]
        "grid_template_row_names" => [grid_template_row_names],
        /// How the children are aligned along the inline axis of their
        /// grid areas.
        #[cfg(feature = "grid")]
        "justify_items" => [justify_items],
    }
});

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
            display: self.display.to_taffy(),
            position: self.position.to_taffy(),
            overflow: self.overflow.to_taffy(),
            size: self.size.to_taffy().map(Into::into),
            min_size: self.min_size.to_taffy(),
            max_size: self.max_size.to_taffy(),
            aspect_ratio: self.aspect_ratio,
            margin: self.margin.to_taffy(),
            padding: self.padding.to_taffy(),
            border: self.border.to_taffy(),
            gap: self.gap.to_taffy(),
            align_items: self
                .align_items
                .map(AlignItems::to_taffy)
                .unwrap_or_default(),
            align_self: self.align_self.map(AlignSelf::to_taffy),
            align_content: self
                .align_content
                .map(AlignContent::to_taffy)
                .unwrap_or_default(),
            justify_content: self
                .justify_content
                .map(JustifyContent::to_taffy)
                .unwrap_or_default(),
            flex_direction: self.flex_direction.to_taffy(),
            flex_wrap: self.flex_wrap.to_taffy(),
            flex_basis: self.flex_basis.to_taffy().into(),
            flex_grow: self.flex_grow,
            flex_shrink: self.flex_shrink,
            #[cfg(feature = "grid")]
            justify_items: self
                .justify_items
                .map(JustifyItems::to_taffy)
                .unwrap_or_default(),
            #[cfg(feature = "grid")]
            justify_self: self.justify_self.map(JustifySelf::to_taffy),
            #[cfg(feature = "grid")]
            grid_template_rows: self
                .grid_template_rows
                .iter()
                .map(TemplateTrack::to_taffy)
                .collect(),
            #[cfg(feature = "grid")]
            grid_template_columns: self
                .grid_template_columns
                .iter()
                .map(TemplateTrack::to_taffy)
                .collect(),
            #[cfg(feature = "grid")]
            grid_auto_rows: self
                .grid_auto_rows
                .iter()
                .map(|track| track.to_taffy())
                .collect(),
            #[cfg(feature = "grid")]
            grid_auto_columns: self
                .grid_auto_columns
                .iter()
                .map(|track| track.to_taffy())
                .collect(),
            #[cfg(feature = "grid")]
            grid_auto_flow: self.grid_auto_flow.to_taffy(),
            #[cfg(feature = "grid")]
            grid_template_areas: to_taffy_areas(&self.grid_template_areas),
            #[cfg(feature = "grid")]
            grid_template_column_names: self.grid_template_column_names.clone(),
            #[cfg(feature = "grid")]
            grid_template_row_names: self.grid_template_row_names.clone(),
            #[cfg(feature = "grid")]
            grid_row: self.grid_row.to_taffy(),
            #[cfg(feature = "grid")]
            grid_column: self.grid_column.to_taffy(),
            ..taffy::Style::default()
        }
    }
}

/// Returns the areas with the size of the grid that they need.
#[cfg(feature = "grid")]
fn to_taffy_areas(areas: &[GridTemplateArea]) -> Option<taffy::GridTemplateAreas<String>> {
    let last_row_line = areas.iter().map(|area| area.row_end).max()?;
    let last_column_line = areas.iter().map(|area| area.column_end).max()?;

    Some(taffy::GridTemplateAreas {
        areas: areas.iter().map(GridTemplateArea::to_taffy).collect(),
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
