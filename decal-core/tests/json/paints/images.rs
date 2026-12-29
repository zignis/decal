use crate::{
    case::Case,
    paints::paint,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(paint {
        ImagePaint::new: ImagePaint::new("a.png"), { "type": "image", "source": "a.png" };
        ImagePaint::new: ImagePaint::new(ImageSource::svg("<path />")),
            { "type": "image", "source": { "svg": "<path />" } };
        ImagePaint::x: ImagePaint::new("a.png").x(0.25),
            { "type": "image", "source": "a.png", "x": 0.25 };
        ImagePaint::y: ImagePaint::new("a.png").y(0.25),
            { "type": "image", "source": "a.png", "y": 0.25 };
        ImagePaint::width: ImagePaint::new("a.png").width(0.5),
            { "type": "image", "source": "a.png", "width": 0.5 };
        ImagePaint::height: ImagePaint::new("a.png").height(0.5),
            { "type": "image", "source": "a.png", "height": 0.5 };
        ImagePaint::cross_origin: ImagePaint::new("a.png").cross_origin(CrossOrigin::Anonymous),
            { "type": "image", "source": "a.png", "cross_origin": "anonymous" };
        ImagePaint::top_left: ImagePaint::new("a.png").top_left(),
            { "type": "image", "source": "a.png", "position": "top_left" }
            => { "type": "image", "source": "a.png", "x": 0, "y": 0 };
        ImagePaint::top_center: ImagePaint::new("a.png").top_center(),
            { "type": "image", "source": "a.png", "position": "top_center" }
            => { "type": "image", "source": "a.png", "y": 0 };
        ImagePaint::top_right: ImagePaint::new("a.png").top_right(),
            { "type": "image", "source": "a.png", "position": "top_right" }
            => { "type": "image", "source": "a.png", "x": 1, "y": 0 };
        ImagePaint::middle_left: ImagePaint::new("a.png").middle_left(),
            { "type": "image", "source": "a.png", "position": "middle_left" }
            => { "type": "image", "source": "a.png", "x": 0 };
        ImagePaint::center: ImagePaint::new("a.png").center(),
            { "type": "image", "source": "a.png", "position": "center" }
            => { "type": "image", "source": "a.png" };
        ImagePaint::middle_right: ImagePaint::new("a.png").middle_right(),
            { "type": "image", "source": "a.png", "position": "middle_right" }
            => { "type": "image", "source": "a.png", "x": 1 };
        ImagePaint::bottom_left: ImagePaint::new("a.png").bottom_left(),
            { "type": "image", "source": "a.png", "position": "bottom_left" }
            => { "type": "image", "source": "a.png", "x": 0, "y": 1 };
        ImagePaint::bottom_center: ImagePaint::new("a.png").bottom_center(),
            { "type": "image", "source": "a.png", "position": "bottom_center" }
            => { "type": "image", "source": "a.png", "y": 1 };
        ImagePaint::bottom_right: ImagePaint::new("a.png").bottom_right(),
            { "type": "image", "source": "a.png", "position": "bottom_right" }
            => { "type": "image", "source": "a.png", "x": 1, "y": 1 };
    })
}
