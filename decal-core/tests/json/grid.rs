use crate::{
    case::{
        Case,
        check,
    },
    nodes::node,
};
use decal::{
    grid::*,
    prelude::*,
};

/// A single column.
pub mod column {
    use decal::{
        grid::TemplateTrack,
        prelude::*,
    };
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(track: TemplateTrack) -> Scene {
        Scene::new(Grid::new().grid_template_columns(vec![track]).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "grid", "grid_template_columns": json })
    }
}

/// The size of the rows that are not in the template.
pub mod row {
    use decal::{
        grid::TrackSize,
        prelude::*,
    };
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(track: TrackSize) -> Scene {
        Scene::new(Grid::new().grid_auto_rows(vec![track]).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "grid", "grid_auto_rows": json })
    }
}

/// The rows of a node in a grid.
pub mod placement {
    use decal::{
        grid::Line,
        prelude::*,
    };
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(line: Line) -> Scene {
        Scene::new(Block::new().grid_row(line).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "block", "grid_row": json })
    }
}

pub fn cases() -> Vec<Case> {
    [containers(), columns(), rows(), placements()]
        .into_iter()
        .flatten()
        .collect()
}

/// The area of a grid from first to second row and first to third column.
fn header() -> GridTemplateArea {
    GridTemplateArea {
        name: "header".to_string(),
        row_start: 1,
        row_end: 2,
        column_start: 1,
        column_end: 3,
    }
}

fn containers() -> Vec<Case> {
    cases!(node {
        Grid::new: Grid::new(), { "type": "grid" };
        Display::Grid: Block::new().display(Display::Grid), { "type": "block", "display": "grid" };
        GridContainer::grid_template_rows:
            Grid::new().grid_template_rows(vec![length(100.0), fr(1.0)]),
            { "type": "grid", "grid_template_rows": [100, "1fr"] };
        GridContainer::grid_template_rows:
            Block::new().display(Display::Grid).grid_template_rows(vec![length(100.0)]),
            { "type": "block", "display": "grid", "grid_template_rows": 100 };
        GridContainer::grid_template_rows: Grid::new().grid_template_rows(vec![]),
            { "type": "grid", "grid_template_rows": [] } => { "type": "grid" };
        GridContainer::grid_template_columns:
            Grid::new().grid_template_columns(vec![percent(0.5), fr(1.0)]),
            { "type": "grid", "grid_template_columns": ["50%", "1fr"] };
        GridContainer::grid_auto_rows:
            Grid::new().grid_auto_rows(vec![length(100.0), fr(1.0)]),
            { "type": "grid", "grid_auto_rows": [100, "1fr"] };
        GridContainer::grid_auto_columns:
            Grid::new().grid_auto_columns(vec![length(100.0)]),
            { "type": "grid", "grid_auto_columns": 100 };

        GridContainer::grid_auto_flow: Grid::new().grid_auto_flow(GridAutoFlow::Column),
            { "type": "grid", "grid_auto_flow": "column" };
        GridAutoFlow::Row: Grid::new().grid_auto_flow(GridAutoFlow::Row),
            { "type": "grid", "grid_auto_flow": "row" } => { "type": "grid" };
        GridAutoFlow::Column: Grid::new().grid_auto_flow(GridAutoFlow::Column),
            { "type": "grid", "grid_auto_flow": "column" };
        GridAutoFlow::RowDense: Grid::new().grid_auto_flow(GridAutoFlow::RowDense),
            { "type": "grid", "grid_auto_flow": "row_dense" };
        GridAutoFlow::ColumnDense: Grid::new().grid_auto_flow(GridAutoFlow::ColumnDense),
            { "type": "grid", "grid_auto_flow": "column_dense" };

        GridContainer::grid_template_areas:
            Grid::new().grid_template_areas(vec![GridTemplateArea {
                name: "header".to_string(),
                row_start: 1,
                row_end: 2,
                column_start: 1,
                column_end: 3,
            }]),
            {
                "type": "grid",
                "grid_template_areas": {
                    "name": "header",
                    "row_start": 1,
                    "row_end": 2,
                    "column_start": 1,
                    "column_end": 3,
                },
            };
        GridContainer::grid_template_areas:
            Grid::new().grid_template_areas(vec![header(), header()]),
            {
                "type": "grid",
                "grid_template_areas": [
                    {
                        "name": "header",
                        "row_start": 1,
                        "row_end": 2,
                        "column_start": 1,
                        "column_end": 3,
                    },
                    {
                        "name": "header",
                        "row_start": 1,
                        "row_end": 2,
                        "column_start": 1,
                        "column_end": 3,
                    },
                ],
            };
        GridContainer::grid_template_column_names:
            Grid::new().grid_template_column_names(vec![
                vec!["start".to_string()],
                vec![],
                vec!["middle".to_string(), "center".to_string()],
            ]),
            { "type": "grid", "grid_template_column_names": [["start"], [], ["middle", "center"]] };
        GridContainer::grid_template_row_names:
            Grid::new().grid_template_row_names(vec![vec!["start".to_string()]]),
            { "type": "grid", "grid_template_row_names": [["start"]] };
        GridContainer::justify_items: Grid::new().justify_items(JustifyItems::Center),
            { "type": "grid", "justify_items": "center" };

        SelfAlignment::justify_self: Block::new().justify_self(JustifySelf::End),
            { "type": "block", "justify_self": "end" };
        SelfAlignment::grid_row: Block::new().grid_row(line(2)),
            { "type": "block", "grid_row": { "line": 2 } };
        SelfAlignment::grid_column: Block::new().grid_column(span(2)),
            { "type": "block", "grid_column": { "span": 2 } };
    })
}

fn columns() -> Vec<Case> {
    cases!(column {
        length: length(100.0), 100;
        length: length(0.0), 0;
        percent: percent(0.5), "50%";
        fr: fr(1.5), "1.5fr";
        min_content: min_content(), "min_content";
        max_content: max_content(), "max_content";
        fit_content: fit_content(units(100)), { "fit_content": 100 };
        fit_content: fit_content(pct(50)), { "fit_content": "50%" };
        flex: flex(2.0), { "flex": 2 } => { "minmax": [0, "2fr"] };
        minmax: minmax(length(100.0), fr(1.0)), { "minmax": [100, "1fr"] };
        // same sizes as a track without a min
        minmax: minmax(length(100.0), length(100.0)), { "minmax": [100, 100] } => 100;
        minmax: minmax(MinTrackSize::Auto, fr(1.0)), { "minmax": ["auto", "1fr"] } => "1fr";

        repeat: repeat(3, vec![fr(1.0)]), { "repeat": { "count": 3, "tracks": "1fr" } };
        repeat: repeat(3, vec![fr(1.0), length(8.0)]),
            { "repeat": { "count": 3, "tracks": ["1fr", 8] } };
        evenly_sized_tracks: evenly_sized_tracks(3).remove(0),
            { "evenly_sized_tracks": 3 }
            => { "repeat": { "count": 3, "tracks": { "minmax": [0, "1fr"] } } };

        TemplateTrack::auto: TemplateTrack::auto(), "auto";
        TemplateTrack::from: TemplateTrack::from(TrackSize::auto()), "auto";
        TemplateTrack::Single: TemplateTrack::Single(TrackSize::auto()), "auto";
        TemplateTrack::Repeat:
            TemplateTrack::Repeat {
                count: 2.into(),
                tracks: vec![fr(1.0), fr(2.0)],
                line_names: vec![vec!["start".to_string()], vec![]],
            },
            { "repeat": { "count": 2, "tracks": ["1fr", "2fr"], "line_names": [["start"], []] } };
        RepetitionCount::from: repeat(RepetitionCount::from(2), vec![fr(1.0)]),
            { "repeat": { "count": 2, "tracks": "1fr" } };
        RepetitionCount::Count: repeat(RepetitionCount::Count(2), vec![fr(1.0)]),
            { "repeat": { "count": 2, "tracks": "1fr" } };
        RepetitionCount::AutoFill: repeat(RepetitionCount::AutoFill, vec![length(8.0)]),
            { "repeat": { "count": "auto_fill", "tracks": 8 } };
        RepetitionCount::AutoFit: repeat(RepetitionCount::AutoFit, vec![]),
            { "repeat": { "count": "auto_fit", "tracks": [] } };
    })
}

fn rows() -> Vec<Case> {
    cases!(row {
        TrackSize::auto: TrackSize::auto(), "auto";
        TrackSize::from: TrackSize::from(MaxTrackSize::Fr(1.0)), "1fr";
        fit_content: fit_content(units(100)), { "fit_content": 100 };

        MinTrackSize::Auto: minmax(MinTrackSize::Auto, length(100.0)), { "minmax": ["auto", 100] };
        MinTrackSize::Length: minmax(MinTrackSize::Length(1.5.into()), fr(1.0)),
            { "minmax": [1.5, "1fr"] };
        MinTrackSize::Length: minmax(MinTrackSize::Length(pct(10)), fr(1.0)),
            { "minmax": ["10%", "1fr"] };
        MinTrackSize::MinContent: minmax(MinTrackSize::MinContent, fr(1.0)),
            { "minmax": ["min_content", "1fr"] };
        MinTrackSize::MaxContent: minmax(MinTrackSize::MaxContent, fr(1.0)),
            { "minmax": ["max_content", "1fr"] };

        MaxTrackSize::Auto: minmax(length(8.0), MaxTrackSize::Auto), { "minmax": [8, "auto"] };
        MaxTrackSize::Length: minmax(length(8.0), MaxTrackSize::Length(1.5.into())),
            { "minmax": [8, 1.5] };
        MaxTrackSize::Length: minmax(length(8.0), MaxTrackSize::Length(pct(10))),
            { "minmax": [8, "10%"] };
        MaxTrackSize::Fr: minmax(length(8.0), MaxTrackSize::Fr(0.5)), { "minmax": [8, "0.5fr"] };
        MaxTrackSize::MinContent: minmax(length(8.0), MaxTrackSize::MinContent),
            { "minmax": [8, "min_content"] };
        MaxTrackSize::MaxContent: minmax(length(8.0), MaxTrackSize::MaxContent),
            { "minmax": [8, "max_content"] };
        MaxTrackSize::FitContent: minmax(length(8.0), MaxTrackSize::FitContent(units(100))),
            { "minmax": [8, { "fit_content": 100 }] };
        MaxTrackSize::FitContent: minmax(length(8.0), MaxTrackSize::FitContent(pct(50))),
            { "minmax": [8, { "fit_content": "50%" }] };
        MaxTrackSize::from: minmax(length(8.0), MaxTrackSize::from(MinTrackSize::MinContent)),
            { "minmax": [8, "min_content"] };
    })
}

fn placements() -> Vec<Case> {
    cases!(placement {
        line: line(2), { "line": 2 };
        line: line(-1), { "line": -1 };
        span: span(2), { "span": 2 };
        span: span(0), { "span": 0 };
        Line::from: Line::from(GridPlacement::Line(4)), { "line": 4 };

        // start and end
        GridPlacement::Auto: Line { start: GridPlacement::Auto, end: GridPlacement::Span(2) },
            ["auto", { "span": 2 }];
        GridPlacement::Auto: Line { start: GridPlacement::Span(2), end: GridPlacement::Auto },
            [{ "span": 2 }, "auto"] => { "span": 2 };
        GridPlacement::Line: Line { start: GridPlacement::Line(1), end: GridPlacement::Line(-1) },
            [{ "line": 1 }, { "line": -1 }];
        GridPlacement::Span: Line { start: line(1), end: GridPlacement::Span(2) },
            [{ "line": 1 }, { "span": 2 }];
        GridPlacement::NamedLine:
            Line {
                start: GridPlacement::NamedLine("header".to_string(), 1),
                end: GridPlacement::NamedLine("header".to_string(), -1),
            },
            [{ "named_line": ["header", 1] }, { "named_line": ["header", -1] }];
        GridPlacement::NamedSpan:
            Line { start: line(1), end: GridPlacement::NamedSpan("footer".to_string(), 2) },
            [{ "line": 1 }, { "named_span": ["footer", 2] }];
    })
}

#[test]
fn grids_match_json_output() {
    check(cases());
}
