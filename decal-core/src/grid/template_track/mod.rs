use super::{
    MaxTrackSize,
    MinTrackSize,
    TrackSize,
    flex,
};
use taffy::{
    GridTemplateComponent,
    GridTemplateRepetition,
};

#[cfg(feature = "serde")]
mod json;

/// How often tracks are repeated.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum RepetitionCount {
    /// A fixed number of repetitions.
    Count(u16),
    /// As often as the tracks fit into the grid.
    AutoFill,
    /// As often as the tracks fit into the grid without the empty tracks.
    AutoFit,
}

impl RepetitionCount {
    fn to_taffy(self) -> taffy::RepetitionCount {
        match self {
            Self::Count(count) => taffy::RepetitionCount::Count(count),
            Self::AutoFill => taffy::RepetitionCount::AutoFill,
            Self::AutoFit => taffy::RepetitionCount::AutoFit,
        }
    }
}

impl From<u16> for RepetitionCount {
    fn from(count: u16) -> Self {
        Self::Count(count)
    }
}

/// An entry of a grid template.
#[derive(Debug, Clone, PartialEq)]
pub enum TemplateTrack {
    /// A single track.
    Single(TrackSize),
    /// Tracks that are repeated.
    Repeat {
        /// How often the tracks are repeated.
        count: RepetitionCount,
        /// The tracks of a repetition.
        tracks: Vec<TrackSize>,
        /// The names of the lines before, between and after the tracks.
        line_names: Vec<Vec<String>>,
    },
}

impl TemplateTrack {
    /// Creates a single track that depends on its content.
    #[must_use]
    pub const fn auto() -> Self {
        Self::Single(TrackSize::auto())
    }

    pub(crate) fn to_taffy(&self) -> GridTemplateComponent<String> {
        match self {
            Self::Single(track) => GridTemplateComponent::Single(track.to_taffy()),
            Self::Repeat {
                count,
                tracks,
                line_names,
            } => {
                // taffy counts the lines of a repetition by their names
                let mut line_names = line_names.clone();
                line_names.resize(tracks.len() + 1, Vec::new());

                GridTemplateComponent::Repeat(GridTemplateRepetition {
                    count: count.to_taffy(),
                    tracks: tracks.iter().map(|track| track.to_taffy()).collect(),
                    line_names,
                })
            }
        }
    }
}

impl From<TrackSize> for TemplateTrack {
    fn from(track: TrackSize) -> Self {
        Self::Single(track)
    }
}

impl From<MinTrackSize> for TemplateTrack {
    fn from(size: MinTrackSize) -> Self {
        Self::Single(size.into())
    }
}

impl From<MaxTrackSize> for TemplateTrack {
    fn from(size: MaxTrackSize) -> Self {
        Self::Single(size.into())
    }
}

/// Repeats tracks in a grid template.
#[must_use]
pub fn repeat<T>(count: T, tracks: Vec<TrackSize>) -> TemplateTrack
where
    T: Into<RepetitionCount>,
{
    TemplateTrack::Repeat {
        count: count.into(),
        tracks,
        line_names: Vec::new(),
    }
}

/// Creates a grid template with a number of tracks that all have the same size.
#[must_use]
pub fn evenly_sized_tracks(count: u16) -> Vec<TemplateTrack> {
    vec![repeat(count, vec![flex(1.0)])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::fr;

    #[test]
    fn repeated_tracks_have_a_list_of_names_for_each_line() {
        let track = repeat(3, vec![fr(1.0), fr(2.0)]).to_taffy();
        let GridTemplateComponent::Repeat(repetition) = track else {
            panic!("expected repeated tracks");
        };

        assert_eq!(repetition.line_names, [const { Vec::<String>::new() }; 3]);
    }
}
