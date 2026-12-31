use decal::prelude::*;
use std::fs;

const TAB_SIZES: [u16; 3] = [2, 4, 8];
const FONT_SIZE: f32 = 16.0;
const LINE_HEIGHT: f32 = 24.0;
/// every char of IBM Plex Mono is 0.6em wide
const CHARACTER_WIDTH: f32 = 0.6 * FONT_SIZE;
const LEVELS: [u32; 2] = [0xedf2fe, 0xd2deff];

const CODE: &str = "\
fn sum(n: &[i32]) -> i32 {
	let mut total = 0;
	for v in n {
		total += v;
	}
	total
}";

fn tabs(line: &str, tab_size: u16) -> Scene {
    let count = line
        .chars()
        .take_while(|character| *character == '\t')
        .count();

    decal! {
        Row {
            for color in &LEVELS[..count] {
                Block {}
                    .width(f32::from(tab_size) * CHARACTER_WIDTH)
                    .background(rgb(*color))
            }
        }
            .height(LINE_HEIGHT)
    }
}

fn sample(tab_size: u16) -> Scene {
    decal! {
        Column {
            Block {
                Column {
                    for line in CODE.lines() {
                        Scene(tabs(line, tab_size))
                    }
                }
                    .position(Position::Absolute)

                Text(CODE).tab_size(tab_size)
            }

            Row {
                Text(text! {
                    "tab_size(",
                    (tab_size.to_string(), { color: rgb(0x3e63dd) }),
                    ")"
                })
                    .font_size(14.0)
                    .color(rgb(0x60646c))
            }
                .padding_top(12)
                .border_top_width(1)
                .border(rgb(0xd9d9e0))
        }
            .gap(24)
    }
}

fn main() {
    let fonts = FontRegistry::new().load_font(
        "IBM Plex Mono",
        include_bytes!("../fonts/IBMPlexMono-Regular.ttf"),
    );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Row {
            for tab_size in TAB_SIZES {
                Scene(sample(tab_size))
            }
        }
            .padding(24)
            .gap(40)
            .background(rgb(0xffffff))
            .color(rgb(0x1c2024))
            .font_family("IBM Plex Mono")
            .font_size(FONT_SIZE)
            .line_height(LINE_HEIGHT)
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
