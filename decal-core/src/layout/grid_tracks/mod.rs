#[cfg(feature = "serde")]
mod json;

use taffy::{
    CompactLength,
    GridTemplateComponent,
    GridTemplateRepetition,
    MaxTrackSizingFunction,
    MinTrackSizingFunction,
    RepetitionCount,
    TrackSizingFunction,
};

/// Converts Decal grid tracks into taffy grid tracks.
pub(crate) fn to_taffy_tracks<T, U>(tracks: &[T]) -> Vec<U>
where
    T: Clone + Into<U>,
{
    tracks.iter().cloned().map(Into::into).collect()
}

/// The size of a grid track between a minimum and a maximum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TrackSize {
    min: TrackBound,
    max: TrackBound,
}

/// The minimum or the maximum size of a grid track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TrackBound {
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
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TemplateTrack {
    Single(TrackSize),
    Repeat {
        count: RepetitionCount,
        tracks: Vec<TrackSize>,
        line_names: Vec<Vec<String>>,
    },
}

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

impl From<TrackSizingFunction> for TrackSize {
    fn from(track: TrackSizingFunction) -> Self {
        Self {
            min: track.min.into_raw().into(),
            max: track.max.into_raw().into(),
        }
    }
}

impl From<TrackSize> for TrackSizingFunction {
    fn from(track: TrackSize) -> Self {
        Self {
            min: track.min.into(),
            max: track.max.into(),
        }
    }
}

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

impl From<TemplateTrack> for GridTemplateComponent<String> {
    fn from(track: TemplateTrack) -> Self {
        match track {
            TemplateTrack::Single(track) => Self::Single(track.into()),
            TemplateTrack::Repeat {
                count,
                tracks,
                mut line_names,
            } => {
                // taffy counts the lines of a repetition by their names
                line_names.resize(tracks.len() + 1, Vec::new());

                Self::Repeat(GridTemplateRepetition {
                    count,
                    tracks: tracks.into_iter().map(Into::into).collect(),
                    line_names,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn keeps_grid_tracks() {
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
            GridTemplateComponent::Repeat(GridTemplateRepetition {
                count: RepetitionCount::AutoFill,
                tracks: vec![fr(1.0), length(5.0)],
                line_names: vec![vec!["start".to_string()], vec![], vec!["end".to_string()]],
            }),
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

    #[test]
    fn repeated_tracks_have_a_list_of_names_for_each_line() {
        let track: GridTemplateComponent<String> = repeat(3, vec![fr(1.0), fr(2.0)]);
        let track = GridTemplateComponent::from(TemplateTrack::from(track));

        let GridTemplateComponent::Repeat(repetition) = track else {
            panic!("expected repeated tracks");
        };
        assert_eq!(repetition.line_names, [const { Vec::<String>::new() }; 3]);
    }
}
