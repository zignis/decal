use decal::prelude::*;
use std::fs;

const COLUMN_WIDTH: f32 = 136.0;

struct Table {
    rtl: bool,
    title: &'static str,
    headings: [&'static str; 3],
    /// name, mean radius and orbital period
    planets: [[&'static str; 3]; 8],
}

const ENGLISH: Table = Table {
    rtl: false,
    title: "Solar System",
    headings: ["Planet", "Radius (km)", "Orbit (days)"],
    planets: [
        ["Mercury", "2,440", "88"],
        ["Venus", "6,052", "225"],
        ["Earth", "6,371", "365"],
        ["Mars", "3,390", "687"],
        ["Jupiter", "69,911", "4,333"],
        ["Saturn", "58,232", "10,758"],
        ["Uranus", "25,362", "30,689"],
        ["Neptune", "24,622", "60,193"],
    ],
};

const ARABIC: Table = Table {
    rtl: true,
    title: "المجموعة الشمسية",
    headings: ["الكوكب", "نصف القطر (كم)", "فترة الدوران (يوم)"],
    planets: [
        ["عطارد", "٢٬٤٤٠", "٨٨"],
        ["الزهرة", "٦٬٠٥٢", "٢٢٥"],
        ["الأرض", "٦٬٣٧١", "٣٦٥"],
        ["المريخ", "٣٬٣٩٠", "٦٨٧"],
        ["المشتري", "٦٩٬٩١١", "٤٬٣٣٣"],
        ["زحل", "٥٨٬٢٣٢", "١٠٬٧٥٨"],
        ["أورانوس", "٢٥٬٣٦٢", "٣٠٬٦٨٩"],
        ["نبتون", "٢٤٬٦٢٢", "٦٠٬١٩٣"],
    ],
};

/// One line of a table with its cells in reading direction
fn line(cells: [&str; 3], rtl: bool) -> Scene {
    decal! {
        Row {
            for cell in cells {
                Text(cell).width(COLUMN_WIDTH)
            }
        }
            .reversed(rtl)
            .padding((10, 20))
    }
}

fn table(table: &Table) -> Scene {
    let rtl = table.rtl;
    let text_align = if rtl {
        TextAlign::Right
    } else {
        TextAlign::Left
    };

    decal! {
        Column {
            Column {
                Text(table.title)
            }
                .padding((12, 20))
                .background(rgb(0xffc53d))
                .color(rgb(0x1c2024))
                .font_size(28.0)
                .line_height(36.0)
                .font_weight(FontWeight::SemiBold)

            Row {
                Scene(line(table.headings, rtl))
            }
                .background(rgb(0x212225))
                .color(rgb(0xb0b4ba))

            for planet in table.planets {
                Scene(line(planet, rtl))
            }
        }
            .text_align(text_align)
            .background(rgb(0x111113))
            .color(rgb(0xedeef0))
    }
}

fn main() {
    let fonts = FontRegistry::new()
        .load_font(
            "IBM Plex Sans Arabic",
            include_bytes!("../fonts/IBMPlexSansArabic-Regular.ttf"),
        )
        .load_font(
            "IBM Plex Sans Arabic",
            include_bytes!("../fonts/IBMPlexSansArabic-SemiBold.ttf"),
        );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Row {
            Scene(table(&ENGLISH))
            Scene(table(&ARABIC))
        }
            .padding(16)
            .gap(16)
            .background(rgb(0xffffff))
            .font_family("IBM Plex Sans Arabic")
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
