use base64::{
    Engine,
    prelude::BASE64_STANDARD,
};
use decal_playground::{
    Options,
    Playground,
};
use std::{
    fs,
    path::Path,
};
use tiny_skia::Pixmap;

const SCALE: f32 = 2.0;

/// Fonts of the snippets.
const FONTS: &[(&str, &str)] = &[
    ("IBM Plex Sans", "../scenes/fonts/IBMPlexSans-Var.ttf"),
    ("IBM Plex Mono", "../scenes/fonts/IBMPlexMono-Regular.ttf"),
    ("Texturina", "../../decal-core/tests/fixtures/Texturina.ttf"),
    (
        "Texturina",
        "../../decal-core/tests/fixtures/Texturina-Italic.ttf",
    ),
    ("Twemoji", "../../decal-core/tests/fixtures/Twemoji.ttf"),
    (
        "IBM Plex Sans Arabic",
        "../examples/right-to-left/fonts/IBMPlexSansArabic-Regular.ttf",
    ),
    ("Fira Code", "../examples/ligatures/fonts/FiraCode-Var.ttf"),
];

fn playground() -> Playground {
    let mut playground = Playground::new("IBM Plex Sans");

    for (family, path) in FONTS {
        playground.add_font(family, fs::read(path).unwrap());
    }

    let image = BASE64_STANDARD.encode(fs::read("../scenes/images/freedo.png").unwrap());
    playground.add_image(
        "<freedo.png>".to_string(),
        format!("data:image/png;base64,{image}"),
    );
    playground
}

#[test]
fn renders_snippets() {
    let mut playground = playground();
    let mut options = Options::new();
    options.png = true;
    options.scale = SCALE;
    let mut failed = Vec::new();

    for entry in fs::read_dir("../snippets").unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap();
        let source = fs::read_to_string(&path).unwrap();
        let expected = Path::new("../src/assets/scenes").join(format!("{name}.png"));
        let expected = Pixmap::load_png(expected).unwrap();

        let output = match playground.render(&source, &options) {
            Ok(output) => output,
            Err(error) => {
                failed.push(format!("{name}: {error:?}"));
                continue;
            }
        };

        if Pixmap::decode_png(&output.bytes).unwrap() != expected {
            failed.push(format!("{name}: does not match the image in the docs"));
        }

        match playground.render(&output.json, &options) {
            Ok(from_json) if from_json.bytes == output.bytes && from_json.json == output.json => {}
            Ok(_) => failed.push(format!("{name}: changes when it is read from JSON")),
            Err(error) => failed.push(format!("{name}: {error:?}\n{}", output.json)),
        }
    }

    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn renders_grid_functions() {
    let source = r"
        use decal::grid::*;

        decal! {
            Grid {
                Block {}.grid_column(span(2))
                Block {}.grid_row(Line { start: line(1), end: span(2) })
            }
                .grid_template_columns(vec![
                    TemplateTrack::auto(),
                    minmax(MinTrackSize::Auto, fr(1.0)),
                    fit_content(units(100)),
                    repeat(RepetitionCount::AutoFill, vec![length(8.0)]),
                ])
                .grid_auto_rows(vec![TrackSize::auto(), flex(1.0)])
                .size(200)
        }
    ";

    if let Err(error) = playground().render(source, &Options::new()) {
        panic!("{error:?}");
    }
}
