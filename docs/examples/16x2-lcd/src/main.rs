use decal::prelude::*;
use std::fs;

const LINES: [&str; 2] = ["this is a 16x2  ", "liquid crystal  "];
const FONT_SIZE: f32 = 48.0;
/// one dot of the char grid; each glyph advances 6 dots / 0.693em
const DOT: f32 = FONT_SIZE * 0.693 / 6.0;

fn main() {
    let fonts = FontRegistry::new().load_font(
        "Display Module",
        include_bytes!("../fonts/DisplayModule2.ttf"),
    );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let screen = RadialGradient::new()
        .r(0.7)
        .stops([(0.0, rgb(0x9cd226)), (1.0, rgb(0x84b41a))]);
    let cage = LinearGradient::bottom().stops([(0.0, rgb(0x3a3f3c)), (1.0, rgb(0x161917))]);
    let rim = LinearGradient::bottom().stops([(0.0, rgb(0x5c635f)), (1.0, rgb(0x161917))]);
    let glass = LinearGradient::bottom().stops([(0.0, rgba(0x00000066)), (1.0, rgba(0xffffff33))]);

    let scene = decal! {
        Column {
            Column {
                // unlit dots behind every char
                Column {
                    for line in LINES {
                        Text("\u{2588}".repeat(line.chars().count()))
                    }
                }
                    .position(Position::Absolute)
                    .color(rgba(0x18200a14))

                for line in LINES {
                    Text(line)
                }
            }
                .padding((DOT * 3.0, DOT * 4.0))
                .corner_radius(DOT)
                .border_width(DOT / 4.0)
                .border(glass)
                .background(screen)
                .font_family("Display Module")
                .font_size(FONT_SIZE)
                .line_height(DOT * 9.0)
                .color(rgb(0x18200a))
        }
            .padding(DOT * 4.0)
            .corner_radius(DOT * 1.5)
            .border_width(DOT / 4.0)
            .border(rim)
            .background(cage)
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
