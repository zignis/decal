let line = PathData::new()
    .move_to(0.0, 80.0)
    .line_to(40.0, 0.0)
    .line_to(80.0, 80.0);

// control point pulls the curve towards it
let quad = PathData::new()
    .move_to(0.0, 80.0)
    .quad_to(40.0, -40.0, 80.0, 80.0);

let cubic = PathData::new()
    .move_to(0.0, 40.0)
    .cubic_to(30.0, -20.0, 50.0, 100.0, 80.0, 40.0);

decal! {
    Row {
        for data in [line, quad, cubic] {
            Path(data)
                .stroke(rgb(0x8b8d98))
                .stroke_width(4.0)
                .stroke_cap(StrokeCap::Round)
        }
    }
        .padding(16)
        .gap(48)
        .align_items(AlignItems::Center)
        .background(rgb(0xffffff))
}
