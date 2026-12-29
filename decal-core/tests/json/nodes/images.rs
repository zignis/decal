use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

/// The source of an image node.
mod source {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(source: ImageSource) -> Scene {
        Scene::new(Image::new(source, 8.0, 4.0).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "image", "source": json, "width": 8, "height": 4 })
    }
}

pub fn cases() -> Vec<Case> {
    [images(), sources()].into_iter().flatten().collect()
}

fn images() -> Vec<Case> {
    cases!(node {
        Image::new: Image::new("a.png", 64.0, 32.0),
            { "type": "image", "source": "a.png", "width": 64, "height": 32 };
        Image::new: Image::new("a.png", 64.0, 32.0),
            { "type": "image", "source": "a.png", "size": [64, 32] }
            => { "type": "image", "source": "a.png", "width": 64, "height": 32 };
        Image::new: Image::new("a.png", 64.0, 32.0).width(pct(50)),
            { "type": "image", "source": "a.png", "width": "50%", "height": 32, "intrinsic_size": [64, 32] };
        Image::new: Image::new("a.png", 8.0, 8.0).size(100),
            { "type": "image", "source": "a.png", "size": 100, "intrinsic_size": 8 }
            => { "type": "image", "source": "a.png", "width": 100, "height": 100, "intrinsic_size": 8 };
        Image::cross_origin: Image::new("a.png", 1.0, 1.0).cross_origin(CrossOrigin::Anonymous),
            { "type": "image", "source": "a.png", "width": 1, "height": 1, "cross_origin": "anonymous" };
    })
}

fn sources() -> Vec<Case> {
    cases!(source {
        ImageSource::href: ImageSource::href("https://example.com/a.png?b=1&c=2"),
            "https://example.com/a.png?b=1&c=2";
        ImageSource::from: ImageSource::from("a.png"), "a.png";
        ImageSource::svg: ImageSource::svg(r#"<circle r="4" />"#),
            { "svg": r#"<circle r="4" />"# };
    })
}
