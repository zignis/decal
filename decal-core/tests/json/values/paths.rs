use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        FillRule::NonZero: Path::new(PathData::new()).fill_rule(FillRule::NonZero),
            { "type": "path", "data": "", "fill_rule": "non_zero" }
            => { "type": "path", "data": "" };
        FillRule::EvenOdd: Path::new(PathData::new()).fill_rule(FillRule::EvenOdd),
            { "type": "path", "data": "", "fill_rule": "even_odd" };

        StrokeCap::Butt: Path::new(PathData::new()).stroke_cap(StrokeCap::Butt),
            { "type": "path", "data": "", "stroke_cap": "butt" }
            => { "type": "path", "data": "" };
        StrokeCap::Round: Path::new(PathData::new()).stroke_cap(StrokeCap::Round),
            { "type": "path", "data": "", "stroke_cap": "round" };
        StrokeCap::Square: Path::new(PathData::new()).stroke_cap(StrokeCap::Square),
            { "type": "path", "data": "", "stroke_cap": "square" };

        StrokeJoin::Miter: Path::new(PathData::new()).stroke_join(StrokeJoin::Miter),
            { "type": "path", "data": "", "stroke_join": "miter" }
            => { "type": "path", "data": "" };
        StrokeJoin::Round: Path::new(PathData::new()).stroke_join(StrokeJoin::Round),
            { "type": "path", "data": "", "stroke_join": "round" };
        StrokeJoin::Bevel: Path::new(PathData::new()).stroke_join(StrokeJoin::Bevel),
            { "type": "path", "data": "", "stroke_join": "bevel" };
    })
}
