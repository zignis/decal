use decal::prelude::*;
use std::fs;

const WIDTH: f32 = 272.0;
const HEIGHT: f32 = 160.0;

fn cell(background: u32, text: Scene) -> Scene {
    decal! {
        Row {
            Scene(text)
        }
            .size((WIDTH, HEIGHT))
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .background(rgb(background))
    }
}

fn gradient() -> Scene {
    let fill = LinearGradient::right().stops([
        (0.0, rgb(0x6e56cf)),
        (0.5, rgb(0xe93d82)),
        (1.0, rgb(0xf76b15)),
    ]);

    decal! {
        Text("Gradient").stencil(fill)
    }
}

fn stripes() -> Scene {
    let tile = r##"
        <rect width="8" height="8" fill="#0090ff" />
        <rect width="4" height="8" fill="#113264" />
    "##;
    let fill = Pattern::new(tile.into())
        .pattern_units(PatternUnits::UserSpaceOnUse)
        .width(8)
        .height(8)
        .transform(PatternTransform::new().rotate(45.0));

    decal! {
        Text("Stripes").stencil(fill)
    }
}

fn outline() -> Scene {
    let ring = Filter::new(|ctx| {
        let thick = ctx
            .morphology(ctx.source_graphic())
            .operator(MorphologyOperator::Dilate)
            .radius(2.0);
        ctx.composite(thick, ctx.source_graphic())
            .operator(CompositeOperator::Out);
    });

    decal! {
        Text("Outline").color(rgb(0x4f3422)).fx(ring)
    }
}

fn layers() -> Scene {
    let shadows =
        [0xffc53d, 0xf76b15, 0xe5484d].map(|color| Filter::drop_shadow(3.0, 3.0, 0.0, rgb(color)));

    decal! {
        Text("Layers").color(rgb(0xffffff)).fx(shadows)
    }
}

fn glow() -> Scene {
    let light = Filter::new(|ctx| {
        let near = ctx.gaussian_blur(ctx.source_graphic()).std_deviation(4.0);
        let far = ctx.gaussian_blur(ctx.source_graphic()).std_deviation(16.0);
        ctx.merge((&far, &far, &near, &near, ctx.source_graphic()));
    })
    // room for the light around the text
    .x(pct(-50.0))
    .y(pct(-100.0))
    .width(pct(200.0))
    .height(pct(300.0));

    decal! {
        Text("Glow").color(rgb(0x7ce2fe)).fx(light)
    }
}

fn emboss() -> Scene {
    decal! {
        Text("Emboss")
            .color(rgb(0xe2e1de))
            .fx([
                Filter::drop_shadow(1.0, 1.0, 0.0, rgb(0x8d8d86)),
                Filter::drop_shadow(-1.0, -1.0, 0.0, rgb(0xffffff)),
            ])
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
            Row {
                Scene(cell(0x1c2024, gradient()))
                Scene(cell(0xffc53d, outline()))
                Scene(cell(0x2f265f, layers()))
            }
            Row {
                Scene(cell(0xe2e1de, emboss()))
                Scene(cell(0x111113, glow()))
                Scene(cell(0xe6f4fe, stripes()))
            }
        }
            .font_family("IBM Plex Sans")
            .font_size(56.0)
            .line_height(72.0)
            .font_weight(FontWeight::Bold)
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
