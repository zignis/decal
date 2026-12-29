use crate::{
    case::Case,
    paints::paint,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(paint {
        Paint::none: Paint::none(), "none";
        Paint::color: Paint::color(Color::rgb(255, 0, 0)), "#ff0000";
        Paint::linear_gradient: Paint::linear_gradient(LinearGradient::new()),
            { "type": "linear_gradient" };
        Paint::radial_gradient: Paint::radial_gradient(RadialGradient::new()),
            { "type": "radial_gradient" };
        Paint::pattern: Paint::pattern(Pattern::new("<path />".to_string())),
            { "type": "pattern", "content": "<path />" };
        Paint::image: Paint::image(ImagePaint::new("a.png")),
            { "type": "image", "source": "a.png" };

        PaintLayer::blend_mode: rgb(0xff0000).into_layer().blend_mode(BlendMode::Multiply),
            { "type": "layer", "paint": "#ff0000", "blend_mode": "multiply" };
        PaintLayer::opacity: rgb(0xff0000).into_layer().opacity(0.5),
            { "type": "layer", "paint": "#ff0000", "opacity": 0.5 };
        PaintLayer::opacity: rgb(0xff0000).into_layer().opacity(1.0),
            { "type": "layer", "paint": "#ff0000", "opacity": 1 } => "#ff0000";

        PaintLayer::from: PaintLayer::from(rgb(0xff0000)), "#ff0000";
    })
}
