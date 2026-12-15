use decal::prelude::*;
use std::fs;

const GITHUB_ICON: &str = r##"<svg viewBox="0 0 16 16" width="20" height="20" fill="#e6edf3"><path d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"></path></svg>"##;

/// Darkens the color towards the bottom.
fn overlay_fill(color: u32) -> impl IntoPaintStack {
    let overlay = LinearGradient::top().stops([(0.0, rgba(0x00000026)), (1.0, rgba(0x00000000))]);
    [rgb(color).into_layer(), overlay.into_layer()]
}

fn badge(label: &str, value: &str, color: u32, icon: Option<&str>) -> Scene {
    let shadow = Filter::drop_shadow(0.0, 1.0, 1.0, rgba(0x00000066));
    decal! {
        Row {
            Row {
                if let Some(svg) = icon {
                    Image(ImageSource::svg(svg), 20.0, 20.0)
                }

                Text(label).fx(shadow.clone())
            }
                .padding((4, 8))
                .gap(10)
                .align_items(AlignItems::Center)
                .background(overlay_fill(0x30363d))

            Row {
                Text(value).fx(shadow)
            }
                .padding((4, 8))
                .background(overlay_fill(color))
        }
            .corner_radius(6.0)
            .overflow_hidden()
    }
}

fn main() {
    // scene uses generic system `monospace` family
    let mut engine =
        Engine::new(EngineOptions::default().fonts(FontRegistry::new().load_system_fonts()));
    let badges = decal! {
        Column {
            Scene(badge("build", "passing", 0x238636, Some(GITHUB_ICON)))
            Scene(badge("version", "0.5.0", 0x1f6feb, None))
            Scene(badge("license", "MIT", 0x8957e5, None))
        }
            .padding(8)
            .gap(12)
            .align_items(AlignItems::Start)
            .font_size(18.0)
            .line_height(24.0)
            .font_family("monospace")
            .font_weight(FontWeight::Normal)
            .color(rgb(0xffffff))
    };

    let (svg, _size) = engine
        .vectorize(&badges, &VectorizeOptions::default())
        .unwrap();

    fs::write("./output.svg", svg).unwrap();

    let (pixmap, _size) = engine
        .rasterize(&badges, &RasterizeOptions::default().scale(2.0))
        .unwrap();

    pixmap.save_png("./output.png").unwrap();
}
