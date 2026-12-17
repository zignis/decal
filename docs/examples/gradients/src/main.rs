use decal::prelude::*;
use std::{
    f32::consts::FRAC_1_SQRT_2,
    fs,
};

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    let gradient_list = [
        rgb(0xffffff).into_layer(),
        LinearGradient::angle(336.0)
            .stops([(0.0, rgb(0x0000ff)), (FRAC_1_SQRT_2, rgba(0x0000ff00))])
            .into(),
        LinearGradient::angle(127.0)
            .stops([(0.0, rgb(0x00ff00)), (FRAC_1_SQRT_2, rgba(0x00ff0000))])
            .into(),
        LinearGradient::angle(217.0)
            .stops([(0.0, rgb(0xff0000)), (FRAC_1_SQRT_2, rgba(0xff000000))])
            .into(),
    ];

    let gradients = decal! {
        Block {}
            .size((640, 480))
            .background(gradient_list)
    };

    let (svg, _size) = engine
        .vectorize(&gradients, &VectorizeOptions::default())
        .unwrap();

    fs::write("./output.svg", svg).unwrap();

    let (pixmap, _size) = engine
        .rasterize(&gradients, &RasterizeOptions::default().scale(2.0))
        .unwrap();

    pixmap.save_png("./output.png").unwrap();
}
