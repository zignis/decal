//! Grid types re-exported from [`taffy`].
//!
//! `auto` and `zero` are not included because the prelude has its own functions
//! with these names. Use [`TrackSizingFunction::AUTO`] and
//! [`GridTemplateComponent::AUTO`] for auto-sized tracks or the full paths
//! under [`taffy::style_helpers`].

pub use taffy::{
    geometry::Line,
    style::{
        GridAutoFlow,
        GridPlacement,
        GridTemplateArea,
        GridTemplateComponent,
        GridTemplateRepetition,
        MaxTrackSizingFunction,
        MinTrackSizingFunction,
        RepetitionCount,
        TrackSizingFunction,
    },
    style_helpers::{
        TaffyAuto,
        TaffyFitContent,
        TaffyGridLine,
        TaffyGridSpan,
        TaffyMaxContent,
        TaffyMinContent,
        evenly_sized_tracks,
        fit_content,
        flex,
        fr,
        length,
        line,
        max_content,
        min_content,
        minmax,
        percent,
        repeat,
        span,
    },
};
