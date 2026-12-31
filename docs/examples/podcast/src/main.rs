use decal::prelude::*;
use std::fs;

const COVER: f32 = 240.0;
const RINGS: f32 = 8.0;
const TEXT: u32 = 0x1c2024;
const MUTED: u32 = 0x60646c;
const ACCENT: u32 = 0x008573;
/// loudness of the episode from start to end (relative pct of the loudest part)
const LEVELS: [u8; 64] = [
    53, 38, 52, 59, 33, 26, 34, 33, 28, 23, 26, 31, 30, 44, 27, 28, 37, 50, 29, 27, 28, 26, 47,
    100, 39, 25, 24, 39, 77, 46, 29, 28, 23, 73, 37, 29, 26, 25, 29, 26, 33, 26, 20, 48, 54, 26,
    21, 26, 85, 28, 25, 40, 26, 26, 22, 27, 40, 28, 30, 31, 31, 38, 46, 27,
];
const BAR_WIDTH: f32 = 4.0;
const BAR_GAP: f32 = 3.0;
const WAVE_WIDTH: f32 = LEVELS.len() as f32 * (BAR_WIDTH + BAR_GAP) - BAR_GAP;
const WAVE_HEIGHT: f32 = 48.0;
const LENGTH: usize = 1150; // in sec
const PLAYED: usize = 431;

fn cover() -> Scene {
    let rings = RadialGradient::new()
        .cx(0.0)
        .cy(1.0)
        .r(1.0 / RINGS)
        .spread_method(SpreadMethod::Repeat)
        .stops([
            (0.0, rgb(0x0d3d38)),
            (0.49, rgb(0x0d3d38)),
            (0.5, rgb(0x12a594)),
            (0.99, rgb(0x12a594)),
            (1.0, rgb(0x0d3d38)),
        ]);

    decal! {
        Block {}.size(COVER).background(rings)
    }
}

fn wave() -> Scene {
    let played = LEVELS.len() * PLAYED / LENGTH;

    decal! {
        Row {
            for (idx, level) in LEVELS.into_iter().enumerate() {
                Block {}
                    .width(BAR_WIDTH)
                    .height(WAVE_HEIGHT * f32::from(level) / 100.0)
                    .background(rgb(if idx < played { ACCENT } else { 0xcdced6 }))
            }
        }
            .height(WAVE_HEIGHT)
            .gap(BAR_GAP)
            .align_items(AlignItems::Center)
    }
}

fn time(seconds: usize) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn main() {
    let fonts = FontRegistry::new().load_font(
        "IBM Plex Sans",
        include_bytes!("../fonts/IBMPlexSans-Var.ttf"),
    );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Row {
            Scene(cover())

            Column {
                Text("Gravity Assist · Season 5, Episode 5").color(rgb(ACCENT)).font_weight(FontWeight::Medium)
                Text("Listening to the Universe")
                    .font_size(36.0)
                    .line_height(44.0)
                    .font_weight(FontWeight::Bold)
                Text("NASA spacecraft deliver stunning visual imagery of the cosmos, but we can also experience that data by turning it into sound.")
                    .margin_top(8)
                    .color(rgb(MUTED))

                Block {}.flex_grow(1.0)
                Scene(wave())
                Row {
                    Text(time(PLAYED))
                    Text(time(LENGTH))
                }
                    .margin_top(4)
                    .justify_content(JustifyContent::SpaceBetween)
                    .color(rgb(MUTED))
                    .font_size(13.0)
            }
                .width(WAVE_WIDTH)
        }
            .padding(16)
            .gap(24)
            .background(rgb(0xffffff))
            .color(rgb(TEXT))
            .font_family("IBM Plex Sans")
            .font_size(16.0)
            .line_height(24.0)
            .text_wrap(TextWrap::Word)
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
