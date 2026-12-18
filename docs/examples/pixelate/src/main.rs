use decal::prelude::*;
use std::{
    fs,
    sync::Arc,
};

const SIZE: f32 = 640.0;
const BLOCK: f32 = 12.0;

/// Based on <https://stackoverflow.com/a/73153855> by JLubberger.
/// Licensed under CC BY-SA 4.0.
fn pixelate() -> Filter {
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

        ctx.morphology()
            .input(dots)
            .operator(MorphologyOperator::Dilate)
            .radius(BLOCK / 2.0)
            .finish();
    })
    .x(0)
    .y(0)
}

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    let scene = decal! {
        Row {
            Image("background.jpg", SIZE, SIZE)
                .position(Position::Absolute)

            Block {}
                .size(SIZE / 1.5)
                .border_width(3.0)
                .border(rgb(0x000000))
                .backdrop_fx(pixelate())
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
