use crate::primitives::{
    Length,
    LengthPercentage,
    Rect,
    Size,
};
use smart_default::SmartDefault;
#[cfg(feature = "grid")]
use taffy::{
    CompactLength,
    GridAutoFlow,
    GridPlacement,
    GridTemplateArea,
    GridTemplateComponent,
    GridTemplateRepetition,
    Line,
    MaxTrackSizingFunction,
    MinTrackSizingFunction,
    RepetitionCount,
    TrackSizingFunction,
};

/// The layout properties of a node.
///
/// # Why
/// Mirrors the parts of [`taffy::Style`] that decal sets. Taffy stores its
/// lengths as raw pointers internally which cannot be sent between threads;
/// therefore lengths are kept in decal types and converted once per render.
#[derive(Debug, Clone, SmartDefault)]
pub(crate) struct LayoutStyle {
    pub(crate) display: taffy::Display,
    pub(crate) position: taffy::Position,
    pub(crate) overflow: taffy::Point<taffy::Overflow>,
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
    pub(crate) align_items: Option<taffy::AlignItems>,
    pub(crate) align_self: Option<taffy::AlignSelf>,
    pub(crate) align_content: Option<taffy::AlignContent>,
    pub(crate) justify_content: Option<taffy::JustifyContent>,
    pub(crate) flex_direction: taffy::FlexDirection,
    pub(crate) flex_wrap: taffy::FlexWrap,
    #[default(Length::auto())]
    pub(crate) flex_basis: Length,
    pub(crate) flex_grow: f32,
    #[default(1.0)]
    pub(crate) flex_shrink: f32,
    #[cfg(feature = "grid")]
    pub(crate) justify_items: Option<taffy::JustifyItems>,
    #[cfg(feature = "grid")]
    pub(crate) justify_self: Option<taffy::JustifySelf>,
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
    /// Returns the taffy style of the node.
    pub(crate) fn to_taffy(&self) -> taffy::Style {
        taffy::Style {
            display: self.display,
            position: self.position,
            overflow: self.overflow,
            size: self.size.into(),
            min_size: self.min_size.into(),
            max_size: self.max_size.into(),
            aspect_ratio: self.aspect_ratio,
            margin: self.margin.into(),
            padding: self.padding.into(),
            border: self.border.into(),
            gap: self.gap.into(),
            align_items: self.align_items,
            align_self: self.align_self,
            align_content: self.align_content,
            justify_content: self.justify_content,
            flex_direction: self.flex_direction,
            flex_wrap: self.flex_wrap,
            flex_basis: self.flex_basis.into(),
            flex_grow: self.flex_grow,
            flex_shrink: self.flex_shrink,
            #[cfg(feature = "grid")]
            justify_items: self.justify_items,
            #[cfg(feature = "grid")]
            justify_self: self.justify_self,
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
            grid_template_areas: self.grid_template_areas.clone(),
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

/// Converts decal grid tracks into taffy grid tracks.
#[cfg(feature = "grid")]
fn to_taffy_tracks<T, U>(tracks: &[T]) -> Vec<U>
where
    T: Clone + Into<U>,
{
    tracks.iter().cloned().map(Into::into).collect()
}

/// The size of a grid track between a minimum and a maximum.
#[cfg(feature = "grid")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TrackSize {
    min: TrackBound,
    max: TrackBound,
}

/// The minimum or the maximum size of a grid track.
#[cfg(feature = "grid")]
#[derive(Debug, Clone, Copy, PartialEq)]
enum TrackBound {
    Auto,
    Length(f32),
    Percent(f32),
    Fr(f32),
    MinContent,
    MaxContent,
    FitContentLength(f32),
    FitContentPercent(f32),
}

/// An entry of a grid template.
#[cfg(feature = "grid")]
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TemplateTrack {
    Single(TrackSize),
    Repeat {
        count: RepetitionCount,
        tracks: Vec<TrackSize>,
        line_names: Vec<Vec<String>>,
    },
}

#[cfg(feature = "grid")]
impl From<CompactLength> for TrackBound {
    fn from(length: CompactLength) -> Self {
        let value = length.value();

        match length.tag() {
            CompactLength::LENGTH_TAG => Self::Length(value),
            CompactLength::PERCENT_TAG => Self::Percent(value),
            CompactLength::FR_TAG => Self::Fr(value),
            CompactLength::MIN_CONTENT_TAG => Self::MinContent,
            CompactLength::MAX_CONTENT_TAG => Self::MaxContent,
            CompactLength::FIT_CONTENT_PX_TAG => Self::FitContentLength(value),
            CompactLength::FIT_CONTENT_PERCENT_TAG => Self::FitContentPercent(value),
            _ => Self::Auto, // `calc()` is not supported
        }
    }
}

#[cfg(feature = "grid")]
impl From<TrackBound> for MinTrackSizingFunction {
    fn from(bound: TrackBound) -> Self {
        match bound {
            TrackBound::Length(value) => Self::length(value),
            TrackBound::Percent(value) => Self::percent(value),
            TrackBound::MinContent => Self::min_content(),
            TrackBound::MaxContent => Self::max_content(),
            _ => Self::auto(), // taffy has no other min sizes
        }
    }
}

#[cfg(feature = "grid")]
impl From<TrackBound> for MaxTrackSizingFunction {
    fn from(bound: TrackBound) -> Self {
        match bound {
            TrackBound::Auto => Self::auto(),
            TrackBound::Length(value) => Self::length(value),
            TrackBound::Percent(value) => Self::percent(value),
            TrackBound::Fr(value) => Self::fr(value),
            TrackBound::MinContent => Self::min_content(),
            TrackBound::MaxContent => Self::max_content(),
            TrackBound::FitContentLength(limit) => Self::fit_content_px(limit),
            TrackBound::FitContentPercent(limit) => Self::fit_content_percent(limit),
        }
    }
}

#[cfg(feature = "grid")]
impl From<TrackSizingFunction> for TrackSize {
    fn from(track: TrackSizingFunction) -> Self {
        Self {
            min: track.min.into_raw().into(),
            max: track.max.into_raw().into(),
        }
    }
}

#[cfg(feature = "grid")]
impl From<TrackSize> for TrackSizingFunction {
    fn from(track: TrackSize) -> Self {
        Self {
            min: track.min.into(),
            max: track.max.into(),
        }
    }
}

#[cfg(feature = "grid")]
impl From<GridTemplateComponent<String>> for TemplateTrack {
    fn from(component: GridTemplateComponent<String>) -> Self {
        match component {
            GridTemplateComponent::Single(track) => Self::Single(track.into()),
            GridTemplateComponent::Repeat(repetition) => Self::Repeat {
                count: repetition.count,
                tracks: repetition.tracks.into_iter().map(Into::into).collect(),
                line_names: repetition.line_names,
            },
        }
    }
}

#[cfg(feature = "grid")]
impl From<TemplateTrack> for GridTemplateComponent<String> {
    fn from(track: TemplateTrack) -> Self {
        match track {
            TemplateTrack::Single(track) => Self::Single(track.into()),
            TemplateTrack::Repeat {
                count,
                tracks,
                line_names,
            } => Self::Repeat(GridTemplateRepetition {
                count,
                tracks: tracks.into_iter().map(Into::into).collect(),
                line_names,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_taffy() {
        assert_eq!(LayoutStyle::default().to_taffy(), taffy::Style::default());
    }

    #[test]
    #[cfg(feature = "grid")]
    fn keeps_grid_tracks() {
        use taffy::style_helpers::{
            TaffyAuto,
            fit_content,
            fr,
            length,
            max_content,
            min_content,
            minmax,
            percent,
            repeat,
        };

        let tracks: Vec<GridTemplateComponent<String>> = vec![
            length(80.0),
            percent(0.5),
            fr(2.0),
            GridTemplateComponent::AUTO,
            min_content(),
            max_content(),
            minmax(length(10.0), fr(1.0)),
            fit_content(length(20.0)),
            fit_content(percent(0.3)),
            repeat(3, vec![fr(1.0), length(5.0)]),
        ];

        let kept: Vec<GridTemplateComponent<String>> = to_taffy_tracks(
            &tracks
                .iter()
                .cloned()
                .map(TemplateTrack::from)
                .collect::<Vec<_>>(),
        );

        assert_eq!(kept, tracks);
    }
}
