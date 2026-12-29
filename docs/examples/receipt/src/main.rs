use decal::prelude::*;
use std::fs;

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
    let depth = TOOTH / 2.0;
    let (base, tip) = if points_down {
        (0.0, depth)
    } else {
        (depth, 0.0)
    };

    // along the teeth and back along the base
    let mut points = vec![(0.0, base)];

    for i in 0..(WIDTH / TOOTH) as usize {
        let x = i as f32 * TOOTH;
        points.push((x + TOOTH / 2.0, tip));
        points.push((x + TOOTH, base));
    }

    decal! {
        Path(PathData::polygon(points)).fill(rgb(PAPER))
    }
}

/// Dashed line across the receipt
fn divider() -> Scene {
    decal! {
        Block {}
            .margin_y(8)
            .border_top_width(1)
            .border(rgb(INK))
            .border_style(BorderStyle::Dashed)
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
                        .width(if (digit >> bit) & 1 == 1 { 3 } else { 1 })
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

                Scene(divider())
                Text(DATE)
                Text("RECEIPT")
                    .font_size(22.0)
                    .line_height(28.0)
                    .align_self(AlignSelf::Center)

                for (name, qty, amount) in ITEMS {
                    Text(line(&format!("{name:<23}{qty:>2}"), amount))
                }

                Scene(divider())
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
