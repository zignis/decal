use decal::prelude::*;
use std::{
    f32::consts::FRAC_1_SQRT_2,
    fs,
};

// receipt from ReceiptLine (Apache-2.0)
const STORE: [&str; 2] = ["Ichigaya Terminal", "1-Y-X Kudan, Chiyoda-ku"];
const DATE: &str = "02-09-2019 19:00";
const ITEMS: [(&str, u32, f32); 2] = [("BEER", 2, 13.00), ("CHIDORI", 2, 172.80)];
const CASH: f32 = 200.00;
const CODE: &str = "2012345678903";
/// chars per line
const COLUMNS: usize = 37;
const WIDTH: f32 = 360.0;
const TOOTH: f32 = 12.0;
const PAPER: u32 = 0xfbfaf6;
const INK: u32 = 0x2b2a26;

/// Zig-zag edge of the torn paper
fn edge(points_down: bool) -> Scene {
    let depth = TOOTH * FRAC_1_SQRT_2;
    // centers the squares on the top or bottom of the row
    let offset = if points_down { 0.0 } else { depth } - TOOTH / 2.0;

    decal! {
        Row {
            for _ in 0..(WIDTH / TOOTH) as usize {
                Block {}
                    .size(TOOTH)
                    .margin_top(offset)
                    .transform(Transform::new().rotate(45.0))
                    .background(rgb(PAPER))
            }
        }
            .width(WIDTH)
            .height(depth)
            .overflow_hidden()
    }
}

/// A label on the left and an amount on the right.
fn line(label: &str, amount: f32) -> String {
    format!("{label:<width$}{amount:>10.2}", width = COLUMNS - 10)
}

/// Bars from the bits of each digit (wide for 1 and narrow for 0)
fn barcode(code: &str) -> Scene {
    decal! {
        Row {
            for digit in code.chars().filter_map(|c| c.to_digit(10)) {
                for bit in 0..4 {
                    Block {}
                        .width(if digit >> bit & 1 == 1 { 3 } else { 1 })
                        .height(48)
                        .background(rgb(INK))
                }
            }
        }
            .gap(2)
    }
}

fn main() {
    let fonts = FontRegistry::new().load_font(
        "IBM Plex Mono",
        include_bytes!("../fonts/IBMPlexMono-Regular.ttf"),
    );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let total: f32 = ITEMS.iter().map(|(_, _, amount)| amount).sum();
    let divider = "-".repeat(COLUMNS);

    let scene = decal! {
        Column {
            Scene(edge(false))

            Column {
                Column {
                    for line in STORE {
                        Text(line)
                    }
                }
                    .align_items(AlignItems::Center)

                Text(divider.clone())
                Text(DATE)
                Text("RECEIPT")
                    .font_size(22.0)
                    .line_height(28.0)
                    .align_self(AlignSelf::Center)

                for (name, qty, amount) in ITEMS {
                    Text(line(&format!("{name:<23}{qty:>2}"), amount))
                }

                Text(divider.clone())
                Text(line("TOTAL", total))
                Text(line("CASH", CASH))
                Text(line("CHANGE", CASH - total))

                Column {
                    Scene(barcode(CODE))
                    Text(CODE)
                }
                    .margin_top(12)
                    .gap(8)
                    .align_items(AlignItems::Center)
            }
                .width(WIDTH)
                .padding((16, 24))
                .gap(6)
                .background(rgb(PAPER))

            Scene(edge(true))
        }
            .font_family("IBM Plex Mono")
            .font_size(14.0)
            .line_height(20.0)
            .color(rgb(INK))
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
