use decal::prelude::*;
use std::fs;

const HOUR: f32 = 10.0;
const MINUTE: f32 = 9.0;
const RADIUS: f32 = 120.0; // face radius
const BEZEL: f32 = RADIUS / 8.0;
const RIM: f32 = 3.0;
const INK: u32 = 0x2b2e30;

/// A spoke from the center outwards rotated by `angle` from 12 o'clock.
fn spoke(angle: f32, inner: f32, outer: f32, width: f32, color: u32) -> Scene {
    let (sin, cos) = angle.to_radians().sin_cos();
    let point = |distance: f32| (RADIUS + distance * sin, RADIUS - distance * cos);
    // round caps reach half the width past each end
    let line = PathData::polyline([point(inner + width / 2.0), point(outer - width / 2.0)]);

    decal! {
        Path(line)
            .position(Position::Absolute)
            .stroke(rgb(color))
            .stroke_width(width)
            .stroke_cap(StrokeCap::Round)
    }
}

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    let face = RadialGradient::new().stops([
        (0.0, rgb(0xe2e8e8)),
        (0.8, rgb(0xd0d7d8)),
        (1.0, rgb(0xb1b9bc)),
    ]);
    // face sits below the ring
    let depth = RadialGradient::new()
        .cx(0.53)
        .cy(0.55)
        .stops([(0.88, rgba(0x00000000)), (1.0, rgba(0x3c506473))]);
    // light from the glass
    let gloss = RadialGradient::new().cx(0.05).cy(-0.35).r(0.95).stops([
        (0.0, rgba(0xffffff80)),
        (0.99, rgba(0xffffff59)),
        (1.0, rgba(0xffffff00)),
    ]);
    // rounded metal ring around the face
    let tube = RadialGradient::new().stops([
        (0.88, rgb(0x8c9093)),
        (0.91, rgb(0xe6e6e6)),
        (0.95, rgb(0xa9a9a9)),
        (0.985, rgb(0xececec)),
        (1.0, rgb(0x5c5c5c)),
    ]);
    // shaded at the bottom left
    let shine = LinearGradient::top_right().stops([
        (0.0, rgba(0x00000073)),
        (0.7, rgba(0xffffff00)),
        (1.0, rgba(0xffffff99)),
    ]);
    let rim = LinearGradient::bottom().stops([(0.0, rgb(0x8f9396)), (1.0, rgb(0xf2f4f5))]);

    let scene = decal! {
        Block {
            Block {
                Block {
                    for minute in 0..60 {
                        if minute % 5 == 0 {
                            Scene(spoke(minute as f32 * 6.0, RADIUS * 0.8, RADIUS * 0.92, RADIUS / 36.0, 0x55595c))
                        } else {
                            Scene(spoke(minute as f32 * 6.0, RADIUS * 0.87, RADIUS * 0.92, RADIUS / 80.0, 0x84898d))
                        }
                    }

                    Block {
                        Scene(spoke((HOUR + MINUTE / 60.0) * 30.0, -RADIUS * 0.15, RADIUS * 0.55, RADIUS / 30.0, INK))
                        Scene(spoke(MINUTE * 6.0, -RADIUS * 0.2, RADIUS * 0.9, RADIUS / 60.0, INK))
                        Scene(spoke(0.0, -RADIUS / 40.0, RADIUS / 40.0, RADIUS / 20.0, INK))
                    }
                        .size(RADIUS * 2.0)
                        .position(Position::Absolute)
                        .fx(Filter::drop_shadow(RADIUS / 40.0, RADIUS / 16.0, RADIUS / 40.0, rgba(0x00000059)))
                }
                    .size(RADIUS * 2.0)
                    .corner_radius(RADIUS)
                    .background([face, depth, gloss])
            }
                .padding(RIM)
                .corner_radius(RADIUS + RIM)
                .background(rim)
        }
            .padding(BEZEL)
            .corner_radius(RADIUS + RIM + BEZEL)
            .background([tube.into_layer(), shine.into_layer()])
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
