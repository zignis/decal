#[cfg(feature = "serde")]
mod json;

use crate::primitives::LengthPercentage;
#[cfg(feature = "schemars")]
pub(super) use json::track_schema;
use taffy::{
    MaxTrackSizingFunction,
    MinTrackSizingFunction,
    TrackSizingFunction,
    style_helpers::TaffyFitContent,
};

/// The minimum size of a grid track.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum MinTrackSize {
    /// The smallest size that the content allows.
    Auto,
    /// A fixed size or a percentage of the grid.
    Length(LengthPercentage),
    /// The size of the content if it wraps wherever possible.
    MinContent,
    /// The size of the content if it does not wrap.
    MaxContent,
}

impl MinTrackSize {
    fn to_taffy(self) -> MinTrackSizingFunction {
        match self {
            Self::Auto => MinTrackSizingFunction::auto(),
            Self::Length(length) => length.to_taffy().into(),
            Self::MinContent => MinTrackSizingFunction::min_content(),
            Self::MaxContent => MinTrackSizingFunction::max_content(),
        }
    }
}

/// The maximum size of a grid track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MaxTrackSize {
    /// The size of the content or more if there is free space.
    Auto,
    /// A fixed size or a percentage of the grid.
    Length(LengthPercentage),
    /// A share of the free space.
    Fr(f32),
    /// The size of the content if it wraps wherever possible.
    MinContent,
    /// The size of the content if it does not wrap.
    MaxContent,
    /// The size of the content up to a limit.
    FitContent(LengthPercentage),
}

impl MaxTrackSize {
    fn to_taffy(self) -> MaxTrackSizingFunction {
        match self {
            Self::Auto => MaxTrackSizingFunction::auto(),
            Self::Length(length) => length.to_taffy().into(),
            Self::Fr(share) => MaxTrackSizingFunction::fr(share),
            Self::MinContent => MaxTrackSizingFunction::min_content(),
            Self::MaxContent => MaxTrackSizingFunction::max_content(),
            Self::FitContent(limit) => MaxTrackSizingFunction::fit_content(limit.to_taffy()),
        }
    }
}

impl From<MinTrackSize> for MaxTrackSize {
    fn from(size: MinTrackSize) -> Self {
        match size {
            MinTrackSize::Auto => Self::Auto,
            MinTrackSize::Length(length) => Self::Length(length),
            MinTrackSize::MinContent => Self::MinContent,
            MinTrackSize::MaxContent => Self::MaxContent,
        }
    }
}

/// The size of a grid track between a minimum and a maximum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackSize {
    /// The minimum size.
    pub min: MinTrackSize,
    /// The maximum size.
    pub max: MaxTrackSize,
}

impl TrackSize {
    /// Creates a [`TrackSize`] that depends on the content of the track.
    #[must_use]
    pub const fn auto() -> Self {
        Self {
            min: MinTrackSize::Auto,
            max: MaxTrackSize::Auto,
        }
    }

    pub(crate) fn to_taffy(self) -> TrackSizingFunction {
        TrackSizingFunction {
            min: self.min.to_taffy(),
            max: self.max.to_taffy(),
        }
    }
}

impl From<MinTrackSize> for TrackSize {
    fn from(size: MinTrackSize) -> Self {
        Self {
            min: size,
            max: size.into(),
        }
    }
}

impl From<MaxTrackSize> for TrackSize {
    fn from(size: MaxTrackSize) -> Self {
        let min = match size {
            MaxTrackSize::Length(length) => MinTrackSize::Length(length),
            MaxTrackSize::MinContent => MinTrackSize::MinContent,
            MaxTrackSize::MaxContent => MinTrackSize::MaxContent,
            // only a maximum can be a share or have a limit
            MaxTrackSize::Auto | MaxTrackSize::Fr(_) | MaxTrackSize::FitContent(_) => {
                MinTrackSize::Auto
            }
        };

        Self { min, max: size }
    }
}

/// Creates a track with a fixed size.
///
/// The value is in layout units.
#[must_use]
pub fn length<V, T>(value: V) -> T
where
    V: Into<f64>,
    T: From<MinTrackSize>,
{
    MinTrackSize::Length(LengthPercentage::units(value.into() as f32)).into()
}

/// Creates a track with a percentage of the size of the grid. The value is
/// interpreted as a normalized fraction.
#[must_use]
pub fn percent<V, T>(value: V) -> T
where
    V: Into<f64>,
    T: From<MinTrackSize>,
{
    MinTrackSize::Length(LengthPercentage::percent_normalized(value.into() as f32)).into()
}

/// Creates a track with the size of its content if it wraps wherever possible.
#[must_use]
pub fn min_content<T>() -> T
where
    T: From<MinTrackSize>,
{
    MinTrackSize::MinContent.into()
}

/// Creates a track with the size of its content if it does not wrap.
#[must_use]
pub fn max_content<T>() -> T
where
    T: From<MinTrackSize>,
{
    MinTrackSize::MaxContent.into()
}

/// Creates a track with a share of the free space. The track is not smaller
/// than its content.
#[must_use]
pub fn fr<V, T>(share: V) -> T
where
    V: Into<f64>,
    T: From<MaxTrackSize>,
{
    MaxTrackSize::Fr(share.into() as f32).into()
}

/// Creates a track with the size of its content up to a limit.
#[must_use]
pub fn fit_content<T>(limit: LengthPercentage) -> T
where
    T: From<MaxTrackSize>,
{
    MaxTrackSize::FitContent(limit).into()
}

/// Creates a track with a share of the free space even if it is too small for
/// the content.
#[must_use]
pub fn flex<V, T>(share: V) -> T
where
    V: Into<f64>,
    T: From<TrackSize>,
{
    minmax(length(0.0), fr(share))
}

/// Creates a track with a size between a minimum and a maximum.
#[must_use]
pub fn minmax<T>(min: MinTrackSize, max: MaxTrackSize) -> T
where
    T: From<TrackSize>,
{
    TrackSize { min, max }.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use taffy::style_helpers;

    #[test]
    fn matches_taffy_tracks() {
        let same = |track: TrackSize, expected: TrackSizingFunction| {
            assert_eq!(track.to_taffy(), expected);
        };

        same(TrackSize::auto(), style_helpers::auto());
        same(length(80.0), style_helpers::length(80.0));
        same(percent(0.5), style_helpers::percent(0.5));
        same(fr(2.0), style_helpers::fr(2.0));
        same(flex(2.0), style_helpers::flex(2.0));
        same(min_content(), style_helpers::min_content());
        same(max_content(), style_helpers::max_content());
        same(
            minmax(length(10.0), fr(1.0)),
            style_helpers::minmax(style_helpers::length(10.0), style_helpers::fr(1.0)),
        );
        same(
            fit_content(LengthPercentage::units(20.0)),
            style_helpers::fit_content(style_helpers::length(20.0)),
        );
        same(
            fit_content(LengthPercentage::percent(30.0)),
            style_helpers::fit_content(style_helpers::percent(0.3)),
        );
    }
}
