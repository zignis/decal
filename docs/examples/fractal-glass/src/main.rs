use decal::prelude::*;
use std::{
    fs,
    sync::Arc,
};
use urlencoding::encode;

const SIZE: f32 = 640.0; // background size
const RIB: f32 = 16.0;
const SHIFT: f32 = 3.0; // how far backdrop shifts across a rib (in ribs)

/// A gradient that repeats across every rib.
fn per_rib() -> LinearGradient {
    LinearGradient::right()
        .units(GradientUnits::UserSpaceOnUse)
        .x2(RIB)
        .spread_method(SpreadMethod::Repeat)
}

fn fractal_glass(engine: &mut Engine, width: f32, height: f32) -> Filter {
    Filter::new(|ctx| {
        let displacement_map = {
            let scene = decal! {
                Block {}
                    .size((width, height))
                    .background(per_rib().stops([(0.0, rgb(0xff8000)), (1.0, rgb(0x008000))]))
            };

            let (svg, _size) = engine
                .vectorize(&scene, &VectorizeOptions::default())
                .unwrap();

            format!("data:image/svg+xml,{}", encode(&svg))
        };

        let map = ctx
            .image(&displacement_map)
            .x(0)
            .y(0)
            .width(width)
            .height(height)
            .finish();

        let refracted = ctx
            .displacement_map()
            .input(FilterInput::source_graphic())
            .map(map)
            .scale(SHIFT * RIB)
            .x_channel(ChannelSelector::R)
            .y_channel(ChannelSelector::G)
            .finish();

        ctx.gaussian_blur()
            .input(refracted)
            .std_deviation((1.0, 4.0))
            .finish();
    })
    .color_interpolation(ColorInterpolation::SRgb)
}

fn main() {
    let mut engine = Engine::new(EngineOptions::default());
    let (width, height) = (SIZE, SIZE / 2.0);
    let scene = decal! {
        Block {
            Image("background.jpg", SIZE, SIZE)
                .position(Position::Absolute)

            Block {}
                .position(Position::Absolute)
                .margin_top(SIZE - height)
                .size((width, height))
                // faint highlight on each rib with groove between them
                .background(per_rib().stops([
                    (0.0, rgba(0xffffff1a)),
                    (0.3, rgba(0xffffff00)),
                    (0.9, rgba(0x00000000)),
                    (1.0, rgba(0x0000001a)),
                ]))
                .border_top_width(1.0)
                .border(LinearGradient::right().stops([
                    (0.0, rgba(0xffffff0d)),
                    (0.5, rgba(0xffffff4d)),
                    (1.0, rgba(0xffffff0d)),
                ]))
                .backdrop_fx(fractal_glass(&mut engine, width, height))
        }
            .size(SIZE)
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
