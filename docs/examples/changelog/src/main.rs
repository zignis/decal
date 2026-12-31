use decal::prelude::*;
use std::fs;

const TEXT: u32 = 0x1c2024;
const MUTED: u32 = 0x60646c;
const LINE: u32 = 0xd9d9e0;
const ACCENT: u32 = 0x3e63dd;

const VERSION: &str = "0.9.0";
const CHANGES: [(Kind, &str); 4] = [
    (Kind::Breaking, "Capability traits have new names"),
    (Kind::New, "Backdrop filters"),
    (Kind::New, "Color glyphs are drawn as vector layers"),
    (Kind::Fixed, "Emojis stay sharp at a higher scale"),
];

/// versions and their dates
const RELEASES: [(&str, &str); 5] = [
    ("0.7.1", "Aug 23"),
    ("0.8.0", "Dec 12"),
    ("0.9.0", "Dec 18"),
    ("0.9.1", "Dec 19"),
    ("0.9.2", "Dec 19"),
];

enum Kind {
    Breaking,
    New,
    Fixed,
}

fn change(kind: &Kind, description: &str) -> Scene {
    let (label, background, color) = match kind {
        Kind::Breaking => ("Breaking", 0xfeebe7, 0xd13415),
        Kind::New => ("New", 0xe6f6eb, 0x218358),
        Kind::Fixed => ("Fixed", 0xe6f4fe, 0x0d74ce),
    };

    decal! {
        Row {
            Text(label)
                .width(140)
                .text_align(TextAlign::Center)
                .background(rgb(background))
                .color(rgb(color))
                .font_size(26.0)
                .font_weight(FontWeight::Medium)
            Text(description)
        }
            .gap(24)
    }
}

fn release(version: &str, date: &str, last: bool) -> Scene {
    let current = version == VERSION;

    decal! {
        Column {
            Row {
                Block {}
                    .size(16)
                    .background(rgb(if current { ACCENT } else { LINE }))

                if !last {
                    Block {}
                        .height(2)
                        .flex_grow(1.0)
                        .background(rgb(LINE))
                }
            }
                .align_items(AlignItems::Center)
                .margin_bottom(12)

            Text(version)
                .font_weight(FontWeight::SemiBold)
                .color(rgb(if current { ACCENT } else { TEXT }))
            Text(date).color(rgb(MUTED))
        }
            .flex_grow(if last { 0.0 } else { 1.0 })
            .font_size(24.0)
            .line_height(32.0)
    }
}

fn main() {
    let fonts = FontRegistry::new().load_font(
        "IBM Plex Sans",
        include_bytes!("../fonts/IBMPlexSans-Var.ttf"),
    );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Column {
            Text(text! { "decal ", (VERSION, { weight: FontWeight::Bold }) })
                .font_size(80.0)
                .line_height(80.0)

            Column {
                for (kind, description) in &CHANGES {
                    Scene(change(kind, description))
                }
            }
                .gap(12)

            Row {
                for (idx, (version, date)) in RELEASES.iter().enumerate() {
                    Scene(release(version, date, idx == RELEASES.len() - 1))
                }
            }
        }
            // size of an Open Graph image
            .size((1200, 630))
            .padding(64)
            .justify_content(JustifyContent::SpaceBetween)
            .background(rgb(0xffffff))
            .color(rgb(TEXT))
            .font_family("IBM Plex Sans")
            .font_size(32.0)
            .line_height(44.0)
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
