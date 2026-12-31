use decal::prelude::*;
use std::fs;

const WIDTH: f32 = 680.0;
const HEIGHT: f32 = 340.0;
/// distance of the tear line from the left
const TEAR: f32 = 520.0;
const PAPER: u32 = 0xffffff;
const NIGHT: u32 = 0x0a0e1c;

/// Bends the light into a curtain and cuts it into rays
fn curtain(seed: u64) -> Filter {
    Filter::new(|ctx| {
        let folds = ctx
            .turbulence()
            .fractal_noise()
            .base_freq((0.006, 0.0))
            .seed(seed);
        let bent = ctx
            .displacement_map(ctx.source_graphic(), folds)
            .scale(240.0)
            .y_channel(ChannelSelector::R);
        let soft = ctx.gaussian_blur(bent).std_deviation((1.0, 6.0));
        let noise = ctx
            .turbulence()
            .fractal_noise()
            .base_freq((0.035, 0.001))
            .num_octaves(4)
            .seed(seed);

        // red as opacity
        let rays = ctx.color_matrix(noise).matrix([
            [0.0; 5],
            [0.0; 5],
            [0.0; 5],
            [3.0, 0.0, 0.0, 0.0, -0.8],
        ]);

        ctx.composite(soft, rays).operator(CompositeOperator::In);
    })
    .y(pct(-50.0))
    .height(pct(200.0))
    .color_interpolation(ColorInterpolation::SRgb)
}

fn aurora(top: f32, seed: u64) -> Scene {
    let light = LinearGradient::bottom().stops([
        (0.0, rgba(0x7a3cff00)),
        (0.5, rgba(0x8a4dff90)),
        (0.75, rgba(0x1fb8d1d0)),
        (0.92, rgb(0x4dffa6)),
        (1.0, rgba(0x4dffa600)),
    ]);

    decal! {
        Block {}
            .position(Position::Absolute)
            .margin_top(top)
            // wider than the ticket so that the bent sides are not visible
            .margin_left(-40)
            .size((WIDTH + 80.0, 220.0))
            .background(light)
            .fx(curtain(seed))
    }
}

/// A round cut in the color of the paper
fn cut(x: f32, y: f32, radius: f32) -> Scene {
    decal! {
        Block {}
            .position(Position::Absolute)
            .margin_left(x - radius)
            .margin_top(y - radius)
            .size(radius * 2.0)
            .corner_radius(radius)
            .background(rgb(PAPER))
    }
}

fn details() -> Scene {
    decal! {
        Column {
            Column {
                Text("Freedo")
                    .font_size(60.0)
                    .line_height(64.0)
                    .font_weight(FontWeight::Bold)
                Text("/freedo")
                    .font_family("IBM Plex Mono")
                    .font_size(24.0)
                    .line_height(32.0)
            }

            Row {
                Row {
                    Text("METEOR").font_size(30.0).line_height(32.0)
                    Row {
                        Text("NIGHT").font_size(16.0).line_height(24.0)
                    }
                        .padding_y(3)
                        .border_y_width(1)
                        .border(rgb(PAPER))
                }
                    .gap(12)
                    .align_items(AlignItems::Center)
                    .font_weight(FontWeight::Bold)

                Column {
                    Text("9:30pm | August 12, 2027")
                    Text("Hosted by Star observatory")
                }
                    .font_family("IBM Plex Mono")
                    .font_size(13.0)
                    .line_height(18.0)
            }
                .gap(24)
                .align_items(AlignItems::Center)
        }
            .width(TEAR)
            .padding((48, 0, 48, 48))
            .justify_content(JustifyContent::SpaceBetween)
    }
}

fn tear_line() -> Scene {
    decal! {
        Column {
            for _ in 0..15 {
                Block {}.size((3, 8)).background(rgb(PAPER))
            }
        }
            .position(Position::Absolute)
            .margin_left(TEAR - 1.5)
            .height(HEIGHT)
            .padding_y(28)
            .justify_content(JustifyContent::SpaceBetween)
    }
}

fn number() -> Scene {
    decal! {
        Row {
            Text("#000812")
                .font_family("IBM Plex Mono")
                .font_size(52.0)
                .line_height(52.0)
                .text_wrap(TextWrap::None)
                .transform(Transform::new().rotate(90.0))
        }
            .width(WIDTH - TEAR)
            .padding_right(16)
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
    }
}

fn main() {
    let fonts = FontRegistry::new()
        .load_font(
            "IBM Plex Sans",
            include_bytes!("../fonts/IBMPlexSans-Var.ttf"),
        )
        .load_font(
            "IBM Plex Mono",
            include_bytes!("../fonts/IBMPlexMono-Regular.ttf"),
        );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Row {
            Row {
                Scene(aurora(-50.0, 10))
                Scene(aurora(-10.0, 15))

                Scene(details())
                Scene(tear_line())
                Scene(number())
            }
                .size((WIDTH, HEIGHT))
                .corner_radius(16)
                .overflow_hidden()
                .background(rgb(NIGHT))

            Scene(cut(0.0, HEIGHT / 2.0, 30.0))
            Scene(cut(WIDTH, HEIGHT / 2.0, 30.0))
            Scene(cut(TEAR, 0.0, 16.0))
            Scene(cut(TEAR, HEIGHT, 16.0))
        }
            .padding(24)
            .background(rgb(PAPER))
            .color(rgb(PAPER))
            .font_family("IBM Plex Sans")
    };

    let (svg, _size) = engine
        .vectorize(&scene, &VectorizeOptions::default())
        .unwrap();

    fs::write("./output.svg", svg).unwrap();

    let (pixmap, _size) = engine
        .rasterize(&scene, &RasterizeOptions::default().scale(2.0))
        .unwrap();

    pixmap.save_png("./output.png").unwrap();
}
