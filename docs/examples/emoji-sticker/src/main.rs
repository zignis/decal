use decal::prelude::*;
use std::fs;

const STICKERS: [(&str, f32); 5] = [
    ("🍕", -8.0),
    ("🌵", 6.0),
    ("🚀", -4.0),
    ("🐙", 10.0),
    ("🍩", -6.0),
];
const SIZE: f32 = 112.0;
const OUTLINE: f32 = SIZE / 14.0;

fn sticker() -> Filter {
    Filter::new(|ctx| {
        let blurred = ctx
            .gaussian_blur()
            .input(FilterInput::source_alpha())
            .std_deviation(OUTLINE / 1.6)
            .finish();
        let white = TransferFunction::linear(0.0, 1.0);
        let outline = ctx
            .component_transfer()
            .input(blurred)
            .func_r(white.clone())
            .func_g(white.clone())
            .func_b(white)
            .func_a(TransferFunction::linear(50.0, -1.5))
            .finish();
        ctx.merge()
            .input(outline)
            .input(FilterInput::source_graphic())
            .finish();
    })
    // room for the outline
    .x(pct(-30.0))
    .y(pct(-30.0))
    .width(pct(160.0))
    .height(pct(160.0))
}

fn main() {
    let fonts = FontRegistry::new().load_font("Twemoji", include_bytes!("../fonts/Twemoji.ttf"));
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let scene = decal! {
        Row {
            for (emoji, angle) in STICKERS {
                Text(emoji)
                    .fx(sticker())
                    .transform(Transform::new().rotate(angle))
            }
        }
            .padding(SIZE / 2.0)
            .gap(SIZE / 3.0)
            .font_family("Twemoji")
            .font_size(SIZE)
            .line_height(SIZE * 1.25)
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
