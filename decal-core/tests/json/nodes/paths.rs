use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

/// The data of a path node.
mod data {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(data: PathData) -> Scene {
        Scene::new(Path::new(data).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "path", "data": json })
    }
}

pub fn cases() -> Vec<Case> {
    [paths(), path_data()].into_iter().flatten().collect()
}

fn paths() -> Vec<Case> {
    cases!(node {
        Path::new: Path::new(PathData::new()), { "type": "path", "data": "" };
        Path::fill: Path::new(PathData::new()).fill(rgb(0xff0000)),
            { "type": "path", "data": "", "fill": "#ff0000" };
        Path::fill_rule: Path::new(PathData::new()).fill_rule(FillRule::EvenOdd),
            { "type": "path", "data": "", "fill_rule": "even_odd" };
        Path::stroke: Path::new(PathData::new()).stroke(rgb(0xff0000)),
            { "type": "path", "data": "", "stroke": "#ff0000" };
        Path::stroke_width: Path::new(PathData::new()).stroke_width(2.5),
            { "type": "path", "data": "", "stroke_width": 2.5 };
        Path::stroke_cap: Path::new(PathData::new()).stroke_cap(StrokeCap::Round),
            { "type": "path", "data": "", "stroke_cap": "round" };
        Path::stroke_join: Path::new(PathData::new()).stroke_join(StrokeJoin::Bevel),
            { "type": "path", "data": "", "stroke_join": "bevel" };
    })
}

fn path_data() -> Vec<Case> {
    cases!(data {
        PathData::new: PathData::new(), "";
        PathData::move_to: PathData::new().move_to(1.0, 2.0).line_to(3.0, 4.0), "M1 2 L3 4";
        PathData::line_to: PathData::new().move_to(0.0, 0.0).line_to(1.5, -2.0), "M0 0 L1.5 -2";
        PathData::quad_to: PathData::new().move_to(0.0, 0.0).quad_to(1.0, 2.0, 3.0, 4.0),
            "M0 0 Q1 2 3 4";
        PathData::cubic_to: PathData::new().move_to(0.0, 0.0).cubic_to(1.0, 2.0, 3.0, 4.0, 5.0, 6.0),
            "M0 0 C1 2 3 4 5 6";
        PathData::close: PathData::new().move_to(0.0, 0.0).line_to(4.0, 0.0).line_to(4.0, 4.0).close(),
            "M0 0 L4 0 L4 4 Z";
        PathData::close: PathData::new().move_to(0.0, 0.0).line_to(4.0, 0.0).line_to(4.0, 4.0).close(),
            "m0,0h4v4z" => "M0 0 L4 0 L4 4 Z";
        PathData::polyline: PathData::polyline([(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]),
            { "polyline": [[0, 0], [4, 0], [4, 4]] } => "M0 0 L4 0 L4 4";
        PathData::polygon: PathData::polygon([(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]),
            { "polygon": [[0, 0], [4, 0], [4, 4]] } => "M0 0 L4 0 L4 4 Z";
    })
}
