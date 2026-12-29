let values = [12.0, 18.0, 15.0, 26.0, 22.0, 34.0, 30.0, 42.0];
let (width, height, max) = (320.0, 120.0, 50.0);
let step = width / (values.len() - 1) as f32;

let mut points = Vec::new();
for (i, value) in values.into_iter().enumerate() {
    points.push((i as f32 * step, height - value / max * height));
}
let line = PathData::polyline(points.clone());

// closes the area along the bottom edge
points.push((width, height));
points.push((0.0, height));
let area = PathData::polygon(points);

decal! {
    Block {
        Block {
            Path(area)
                .position(Position::Absolute)
                .fill(LinearGradient::bottom().stops([(0.0, rgba(0x8b8d9859)), (1.0, rgba(0x8b8d9800))]))

            Path(line)
                .position(Position::Absolute)
                .stroke(rgb(0x8b8d98))
                .stroke_width(3.0)
                .stroke_cap(StrokeCap::Round)
                .stroke_join(StrokeJoin::Round)
        }
            .size((width, height))
    }
        .padding(16)
        .background(rgb(0xffffff))
}
