use decal::prelude::*;
use std::{
    env,
    fs,
    path::Path,
    sync::Arc,
};

mod scenes {
    #![allow(clippy::all, unused)]
    use decal::prelude::*;
    include!(concat!(env!("OUT_DIR"), "/scenes.rs"));
}

// renders every snippet in `/snippets` to images for docs

const SCALE: f32 = 2.0; // raster scaling
const OUT_DIR: &str = "../src/assets/scenes";
/// images used in snippets are resolved to local files
const IMAGES: &[(&str, &str)] = &[("<freedo.png>", "images/freedo.png")];

fn engine() -> Engine {
    let fonts = FontRegistry::new()
        .load_font(
            "IBM Plex Sans",
            fs::read("fonts/IBMPlexSans-Var.ttf").unwrap(),
        )
        .load_font(
            "IBM Plex Mono",
            fs::read("fonts/IBMPlexMono-Regular.ttf").unwrap(),
        )
        .load_font(
            "Texturina",
            fs::read("../../decal-core/tests/fixtures/Texturina.ttf").unwrap(),
        )
        .load_font(
            "Texturina",
            fs::read("../../decal-core/tests/fixtures/Texturina-Italic.ttf").unwrap(),
        )
        .load_font(
            "Twemoji",
            fs::read("../../decal-core/tests/fixtures/Twemoji.ttf").unwrap(),
        )
        .load_font(
            "IBM Plex Sans Arabic",
            fs::read("../examples/right-to-left/fonts/IBMPlexSansArabic-Regular.ttf").unwrap(),
        )
        .load_font(
            "Fira Code",
            fs::read("../examples/ligatures/fonts/FiraCode-Var.ttf").unwrap(),
        )
        .default_family("IBM Plex Sans");

    Engine::new(EngineOptions::default().fonts(fonts))
}

fn main() {
    let filter: Vec<String> = env::args().skip(1).collect();
    let mut engine = engine();
    let img_options = ImageOptions::default().href_string_resolver(|href, _| {
        let (_, path) = IMAGES.iter().find(|(url, _)| *url == href)?;
        let image = fs::read(path).ok()?;
        Some(ImageKind::PNG(Arc::new(image)))
    });
    let options = RasterizeOptions::default().scale(SCALE).image(img_options);

    fs::create_dir_all(OUT_DIR).unwrap();

    for (name, build) in scenes::SCENES {
        if !filter.is_empty() && !filter.iter().any(|x| x == name) {
            continue;
        }

        let scene = build();
        let (pixmap, size) = engine
            .rasterize(&scene, &options)
            .unwrap_or_else(|err| panic!("{name}: {err}"));

        let path = Path::new(OUT_DIR).join(format!("{name}.png"));
        pixmap.save_png(&path).unwrap();
        println!("[{}x{}] {name}", size.width(), size.height());
    }
}
