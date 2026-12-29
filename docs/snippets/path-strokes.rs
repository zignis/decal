let corner = PathData::polyline([(12.0, 60.0), (44.0, 12.0), (76.0, 60.0)]);

decal! {
    Row {
        for (cap, join) in [
            (StrokeCap::Butt, StrokeJoin::Miter),
            (StrokeCap::Round, StrokeJoin::Round),
            (StrokeCap::Square, StrokeJoin::Bevel),
        ] {
            Path(corner.clone())
                .stroke(rgb(0x8b8d98))
                .stroke_width(14.0)
                .stroke_cap(cap)
                .stroke_join(join)
        }
    }
        .padding(16)
        .gap(32)
        .background(rgb(0xffffff))
}
