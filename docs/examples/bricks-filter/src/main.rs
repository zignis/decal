use decal::prelude::*;
use std::{
    fs,
    sync::Arc,
};

const SIZE: f32 = 640.0;
const BLOCK: f32 = 24.0;

/// shading for a single brick lit from the top left
const BRICK: &str = "data:image/svg+xml,\
<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'>\
<rect width='16' height='16' fill='rgb(40,40,40)'/>\
<rect x='0.5' y='0.5' width='15' height='15' fill='rgb(128,128,128)'/>\
<circle cx='7.6' cy='7.6' r='4.5' fill='rgb(170,170,170)'/>\
<circle cx='8.7' cy='8.7' r='4.5' fill='rgb(72,72,72)'/>\
<circle cx='8' cy='8' r='4.5' fill='rgb(128,128,128)'/>\
</svg>";

/// Pixelates the input and shades each cell as a brick.
///
/// Pixelation based on <https://stackoverflow.com/a/73153855> JLubberger.
/// Licensed under CC BY-SA 4.0.
fn bricks() -> Filter {
    Filter::new(|ctx| {
        let dot = ctx
            .flood()
            .x(BLOCK / 2.0 - 1.0)
            .y(BLOCK / 2.0 - 1.0)
            .width(2)
            .height(2)
            .finish();
        let cell = ctx
            .composite()
            .input(dot)
            .width(BLOCK)
            .height(BLOCK)
            .finish();
        let grid = ctx.tile().input(cell).finish();
        let dots = ctx
            .composite()
            .input(FilterInput::source_graphic())
            .input2(grid)
            .operator(CompositeOperator::r#in())
            .finish();
        let pixels = ctx
            .morphology()
            .input(dots)
            .operator(MorphologyOperator::Dilate)
            .radius(BLOCK / 2.0)
            .finish();
        let brick = ctx
            .image(BRICK)
            .x(0)
            .y(0)
            .width(BLOCK)
            .height(BLOCK)
            .finish();
        let shading = ctx.tile().input(brick).finish();

        ctx.blend()
            .input(shading)
            .input2(pixels)
            .mode(BlendMode::HardLight)
            .finish();
    })
    .x(0)
    .y(0)
    .color_interpolation(ColorInterpolation::SRgb)
}

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    let scene = decal! {
        Row {
            Image("background.jpg", SIZE, SIZE)
                .position(Position::Absolute)

            Block {}
                .size(BLOCK * 22.0)
                .backdrop_fx(bricks())
        }
            .size(SIZE)
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
    };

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
