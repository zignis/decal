use decal::prelude::*;
use std::fs;

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    let surface = decal! {
        Block {}
            .size((640, 320))
            .background(rgb(0x0))
            .fx(
                Filter::new(|ctx| {
                    let noise = ctx.turbulence().fractal_noise().base_freq(0.1).num_octaves(4);
                    let shine = ctx
                        .specular_lighting(noise, LightSource::distant_light(225.0, 35.0))
                        .surface_scale(5.0)
                        .specular_exponent(20.0)
                        .lighting_color(rgb((255, 240, 200)));

                    ctx.composite(shine, ctx.source_alpha()).operator(CompositeOperator::In);
                })
            )
    };

    let (svg, _size) = engine
        .vectorize(&surface, &VectorizeOptions::default())
        .unwrap();

    fs::write("./output.svg", svg).unwrap();

    let (pixmap, _size) = engine
        .rasterize(&surface, &RasterizeOptions::default().scale(2.0))
        .unwrap();

    pixmap.save_png("./output.png").unwrap();
}
