use decal::prelude::*;
use std::fs;

const TEXT: u32 = 0x1c2024;
const MUTED: u32 = 0x60646c;
const LINE: u32 = 0xd9d9e0;
const SUN: u32 = 0xffba18;
const CLOUD: u32 = 0x8b8d98;
const RAIN: u32 = 0x0090ff;

/// weekday, icon name, icon color, lowest and highest temperature
const DAYS: [(&str, &str, u32, i32, i32); 7] = [
    ("Mon", "sunny", SUN, 14, 26),
    ("Tue", "sunny", SUN, 16, 28),
    ("Wed", "cloud", CLOUD, 15, 22),
    ("Thu", "thunderstorm", RAIN, 12, 18),
    ("Fri", "water_drop", RAIN, 9, 15),
    ("Sat", "foggy", CLOUD, 7, 16),
    ("Sun", "air", CLOUD, 10, 21),
];

fn icon(name: &str, color: u32) -> Scene {
    decal! {
        Text(name)
            .font_family("Material Icons")
            .font_size(24.0)
            .color(rgb(color))
    }
}

fn range(low: i32, high: i32) -> Scene {
    let coldest = DAYS.iter().map(|day| day.3).min().unwrap_or(low);
    let warmest = DAYS.iter().map(|day| day.4).max().unwrap_or(high);
    let position = |degrees: i32| 100.0 * (degrees - coldest) as f32 / (warmest - coldest) as f32;

    decal! {
        Row {
            Block {}
                .height(4)
                .width(pct(position(high) - position(low)))
                .margin_left(pct(position(low)))
                .background(rgb(0x3e63dd))
        }
            .width(160)
            .background(rgb(0xe8e8ec))
    }
}

fn main() {
    let fonts = FontRegistry::new()
        .load_font(
            "IBM Plex Sans",
            include_bytes!("../fonts/IBMPlexSans-Var.ttf"),
        )
        .load_font(
            "Material Icons",
            include_bytes!("../fonts/MaterialIcons-Regular.ttf"),
        );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Column {
            for (idx, (weekday, name, color, low, high)) in DAYS.into_iter().enumerate() {
                if idx > 0 {
                    Block {}.height(1).background(rgb(LINE))
                }

                Row {
                    Text(weekday).width(48).font_weight(FontWeight::Medium)
                    Scene(icon(name, color))
                    Text(format!("{low}°"))
                        .width(48)
                        .text_align(TextAlign::Right)
                        .color(rgb(MUTED))
                    Scene(range(low, high))
                    Text(format!("{high}°")).width(32)
                }
                    .gap(12)
                    .align_items(AlignItems::Center)
            }
        }
            .padding(16)
            .gap(12)
            .background(rgb(0xffffff))
            .color(rgb(TEXT))
            .font_family("IBM Plex Sans")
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
