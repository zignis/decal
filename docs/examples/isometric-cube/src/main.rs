use decal::prelude::*;
use std::{
    f32::consts::FRAC_1_SQRT_2,
    fs,
};

const SIZE: f32 = 240.0; // edge of the cube
const PADDING: f32 = 48.0;
/// How far faces reach under each other so their shared edges have no gaps.
const BLEED: f32 = 0.5;
/// How far the cube is turned around its vertical axis in degrees.
const TURN: f32 = 45.0;

fn gradient(direction: LinearGradient, from: u32, to: u32) -> LinearGradient {
    direction.stops([(0.0, rgb(from)), (1.0, rgb(to))])
}

/// A face of the cube. `facing` turns it from the front to its side and
/// `center` is where its center is seen.
fn face(paint: LinearGradient, facing: Transform, tilt: f32, center: (f32, f32)) -> Scene {
    let size = SIZE + BLEED;

    decal! {
        Block {}
            .size(size)
            .position(Position::Absolute)
            .margin((center.1 - size / 2.0, 0.0, 0.0, center.0 - size / 2.0))
            .transform(facing.rotate_y(TURN).rotate_x(tilt))
            .background(paint)
    }
}

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    // isometric angle that shows the top
    let tilt = -FRAC_1_SQRT_2.atan().to_degrees();
    let (turn_sin, turn_cos) = TURN.to_radians().sin_cos();
    let (tilt_sin, tilt_cos) = tilt.to_radians().sin_cos();

    // size of the cube in the view
    let width = SIZE * (turn_sin + turn_cos);
    let height = SIZE * (tilt_cos - tilt_sin * (turn_sin + turn_cos));
    let (x, y) = (PADDING + width / 2.0, PADDING + height / 2.0);

    // each face is half an edge out from the center of the cube
    let half = SIZE / 2.0;
    let top = (x, y - half * tilt_cos);
    let left = (x - half * turn_cos, y - half * tilt_sin * turn_sin);
    let front = (x + half * turn_sin, y - half * tilt_sin * turn_cos);

    // lit from the top left
    let top_paint = gradient(LinearGradient::bottom_right(), 0xcdf87c, 0x89d972);
    let left_paint = gradient(LinearGradient::top_right(), 0x438e62, 0x83d370);
    let front_paint = gradient(LinearGradient::bottom_right(), 0x276955, 0x133134);

    let scene = decal! {
        Block {
            // back to front
            Scene(face(left_paint, Transform::new().rotate_y(-90.0), tilt, left))
            Scene(face(front_paint, Transform::new(), tilt, front))
            Scene(face(top_paint, Transform::new().rotate_x(90.0), tilt, top))
        }
            .width(width + 2.0 * PADDING)
            .height(height + 2.0 * PADDING)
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
