use decal::prelude::*;
use std::{
    f32::consts::FRAC_PI_6,
    fs,
};

const SIZE: f32 = 192.0;
const PADDING: f32 = 48.0;
const BLEED: f32 = 0.5; // how far each face extends under next one to avoid gaps

fn gradient(direction: LinearGradient, from: u32, to: u32) -> LinearGradient {
    direction.stops([(0.0, rgb(from)), (1.0, rgb(to))])
}

/// A square is mapped onto the face by the `(x, y)` axes of the matrix around
/// its top-left corner at `origin`.
fn face(paint: LinearGradient, x: (f32, f32), y: (f32, f32), origin: (f32, f32)) -> Scene {
    decal! {
        Block {}
            .size(SIZE + BLEED)
            .position(Position::Absolute)
            .margin((origin.1, 0.0, 0.0, origin.0))
            .transform(Transform::matrix(x.0, x.1, y.0, y.1, 0.0, 0.0))
            .background(paint)
    }
}

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    // iso axes are 30° from the horizontal
    let (sin, cos) = FRAC_PI_6.sin_cos();
    // top corner of the cube
    let (x, y) = (PADDING + cos * SIZE, PADDING);
    // lit from the top left
    let top = gradient(LinearGradient::top_right(), 0xcdf87c, 0x89d972);
    let left = gradient(LinearGradient::top_right(), 0x438e62, 0x83d370);
    let right = gradient(LinearGradient::bottom_right(), 0x276955, 0x133134);

    let scene = decal! {
        Block {
            // back to front
            Scene(face(left, (cos, sin), (0.0, 1.0), (x - cos * SIZE, y + sin * SIZE)))
            Scene(face(right, (cos, -sin), (0.0, 1.0), (x, y + SIZE)))
            Scene(face(top, (cos, sin), (-cos, sin), (x, y)))
        }
            .width(2.0 * (cos * SIZE + PADDING))
            .height(2.0 * (SIZE + PADDING))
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
