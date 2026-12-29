use crate::{
    case::Case,
    paints::paint,
};
use decal::prelude::*;

/// How the view box of a pattern is scaled and aligned.
mod ratio {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(ratio: PreserveAspectRatio) -> Scene {
        super::paint::scene(Pattern::new(String::new()).preserve_aspect_ratio(ratio))
    }

    pub fn json(json: Value) -> Value {
        super::paint::json(json!({
            "type": "pattern",
            "content": "",
            "preserve_aspect_ratio": json,
        }))
    }
}

pub fn cases() -> Vec<Case> {
    [patterns(), ratios()].into_iter().flatten().collect()
}

fn patterns() -> Vec<Case> {
    cases!(paint {
        Pattern::new: Pattern::new("<path />".to_string()),
            { "type": "pattern", "content": "<path />" };
        Pattern::pattern_units:
            Pattern::new(String::new()).pattern_units(PatternUnits::UserSpaceOnUse),
            { "type": "pattern", "content": "", "pattern_units": "user_space_on_use" };
        Pattern::pattern_content_units:
            Pattern::new(String::new())
                .pattern_content_units(PatternContentUnits::ObjectBoundingBox),
            { "type": "pattern", "content": "", "pattern_content_units": "object_bounding_box" };
        Pattern::x: Pattern::new(String::new()).x(4),
            { "type": "pattern", "content": "", "x": 4 };
        Pattern::y: Pattern::new(String::new()).y(4),
            { "type": "pattern", "content": "", "y": 4 };
        Pattern::width: Pattern::new(String::new()).width(pct(10)),
            { "type": "pattern", "content": "", "width": "10%" };
        Pattern::height: Pattern::new(String::new()).height(4),
            { "type": "pattern", "content": "", "height": 4 };
        Pattern::preserve_aspect_ratio:
            Pattern::new(String::new())
                .preserve_aspect_ratio(PreserveAspectRatio::new().x_min_y_max().slice()),
            { "type": "pattern", "content": "", "preserve_aspect_ratio": ["x_min_y_max", "slice"] };
        Pattern::view_box: Pattern::new(String::new()).view_box(ViewBox::new(0.0, 1.0, 2.0, 3.0)),
            { "type": "pattern", "content": "", "view_box": [0, 1, 2, 3] };
        ViewBox::new: Pattern::new(String::new()).view_box(ViewBox::new(-1.5, 0.0, 8.0, 8.0)),
            { "type": "pattern", "content": "", "view_box": [-1.5, 0, 8, 8] };
        Pattern::transform:
            Pattern::new(String::new()).transform(PatternTransform::new().scale((2.0, 3.0))),
            { "type": "pattern", "content": "", "transform": { "scale": [2, 3] } }
            => { "type": "pattern", "content": "", "transform": { "matrix": [2, 0, 0, 3, 0, 0] } };
    })
}

fn ratios() -> Vec<Case> {
    cases!(ratio {
        PreserveAspectRatio::new: PreserveAspectRatio::new(), "x_mid_y_mid" => null;
        PreserveAspectRatio::align_none: PreserveAspectRatio::new().align_none(), "align_none";
        PreserveAspectRatio::x_min_y_min: PreserveAspectRatio::new().x_min_y_min(), "x_min_y_min";
        PreserveAspectRatio::x_mid_y_min: PreserveAspectRatio::new().x_mid_y_min(), "x_mid_y_min";
        PreserveAspectRatio::x_max_y_min: PreserveAspectRatio::new().x_max_y_min(), "x_max_y_min";
        PreserveAspectRatio::x_min_y_mid: PreserveAspectRatio::new().x_min_y_mid(), "x_min_y_mid";
        PreserveAspectRatio::x_mid_y_mid: PreserveAspectRatio::new().x_mid_y_mid(), "x_mid_y_mid"
            => null;
        PreserveAspectRatio::x_max_y_mid: PreserveAspectRatio::new().x_max_y_mid(), "x_max_y_mid";
        PreserveAspectRatio::x_min_y_max: PreserveAspectRatio::new().x_min_y_max(), "x_min_y_max";
        PreserveAspectRatio::x_mid_y_max: PreserveAspectRatio::new().x_mid_y_max(), "x_mid_y_max";
        PreserveAspectRatio::x_max_y_max: PreserveAspectRatio::new().x_max_y_max(), "x_max_y_max";
        PreserveAspectRatio::meet: PreserveAspectRatio::new().meet(), "meet" => null;
        PreserveAspectRatio::meet: PreserveAspectRatio::new().x_min_y_min().slice().meet(),
            ["x_min_y_min", "meet"] => "x_min_y_min";
        PreserveAspectRatio::slice: PreserveAspectRatio::new().slice(), "slice"
            => ["x_mid_y_mid", "slice"];
    })
}
