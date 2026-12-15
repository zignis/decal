use decal::prelude::*;
use std::{
    fs,
    sync::Arc,
};

/// A frosted layer.
fn frosted((x, y): (f32, f32), corner_radius: f32, blur: f32) -> Scene {
    decal! {
        Block {}
            .position(Position::Absolute)
            .margin((y, 0.0, 0.0, x))
            .size(240)
            .corner_radius(corner_radius)
            .border_width(2)
            .border(rgba(0xffffff5f))
            .background(rgba(0xffffff33))
            .backdrop_fx(Filter::blur(blur))
    }
}

fn main() {
    let scene = decal! {
        Block {
            Image("background.jpg", 480.0, 480.0)
                .position(Position::Absolute)
            Scene(frosted((60.0, 60.0), 0.0, 15.0))
            // circle also blurs the square behind it
            Scene(frosted((180.0, 180.0), 120.0, 3.0))
        }
            .size(480)
    };

    let mut engine = Engine::new(EngineOptions::default());

    let (svg, _size) = engine
        .vectorize(&scene, &VectorizeOptions::default())
        .unwrap();

    fs::write("./output.svg", svg).unwrap();

    // resolve background image to local file
    let options = RasterizeOptions::default().scale(2.0).image(
        ImageOptions::default()
            .href_string_resolver(|href, _| Some(ImageKind::JPEG(Arc::new(fs::read(href).ok()?)))),
    );
    let (pixmap, _size) = engine.rasterize(&scene, &options).unwrap();

    pixmap.save_png("./output.png").unwrap();
}
