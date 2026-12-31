use decal::{
    grid::fr,
    prelude::*,
};
use std::fs;

/// features of Fira Code and the chars that they change
const FEATURES: [(&[u8; 4], &str); 9] = [
    (b"ss01", "r"),
    (b"ss02", "<="),
    (b"ss03", "&"),
    (b"ss04", "$"),
    (b"ss05", "@"),
    (b"ss06", r"\\"),
    (b"ss07", "=~"),
    (b"ss08", "=="),
    (b"zero", "0"),
];
const COLUMNS: usize = 3;

fn tile(tag: &[u8; 4], characters: &str) -> Scene {
    let halves = [
        (0xf0f0f3, 0x60646c, FontFeature::off(tag)),
        (0x3e63dd, 0xffffff, FontFeature::on(tag)),
    ];

    decal! {
        Column {
            Row {
                for (background, color, feature) in halves {
                    Row {
                        Text(characters).font_features([feature])
                    }
                        .size(96)
                        .align_items(AlignItems::Center)
                        .justify_content(JustifyContent::Center)
                        .background(rgb(background))
                        .color(rgb(color))
                }
            }
                .font_size(48.0)
                .line_height(56.0)

            Text(String::from_utf8_lossy(tag).into_owned())
        }
            .gap(8)
    }
}

fn main() {
    let fonts =
        FontRegistry::new().load_font("Fira Code", include_bytes!("../fonts/FiraCode-Var.ttf"));
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Grid {
            for (tag, characters) in FEATURES {
                Scene(tile(tag, characters))
            }
        }
            .grid_template_columns(vec![fr(1.0); COLUMNS])
            .padding(16)
            .gap(16)
            .background(rgb(0xffffff))
            .color(rgb(0x1c2024))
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
