use decal::{
    grid::fr,
    prelude::*,
};
use std::fs;

const LIGATURES: [&str; 12] = [
    "->", "=>", "<->", "~>", "!=", "==", "===", ">=", "|>", "::", "</>", "www",
];
const COLUMNS: usize = 4;
const LINE: u32 = 0xd9d9e0;

fn cell(chars: &str) -> Scene {
    decal! {
        Column {
            Text(chars)
                .color(rgb(0x3a5bc7))
                .font_size(48.0)
                .line_height(56.0)

            Text(chars)
                .font_features([FontFeature::off(b"calt")])
        }
            .padding(24)
            .gap(16)
            .align_items(AlignItems::Center)
            .background(rgb(0xffffff))
    }
}

fn main() {
    let fonts =
        FontRegistry::new().load_font("Fira Code", include_bytes!("../fonts/FiraCode-Var.ttf"));
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Column {
            Grid {
                for chars in LIGATURES {
                    Scene(cell(chars))
                }
            }
                .grid_template_columns(vec![fr(1.0); COLUMNS])
                .width(640)
                .gap(1)
                .border_width(1)
                .border(rgb(LINE))
                .background(rgb(LINE))
        }
            .color(rgb(0x60646c))
            .font_family("Fira Code")
            .font_size(16.0)
            .line_height(24.0)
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
