let leaf = PathData::new()
    .move_to(0.0, 96.0)
    .quad_to(0.0, 0.0, 96.0, 0.0)
    .quad_to(96.0, 96.0, 0.0, 96.0)
    .close();

decal! {
    Row {
        Path(leaf.clone())
            .fill(rgb(0xffc53d))

        Path(leaf.clone())
            .stroke(rgb(0x1c2024))
            .stroke_width(4.0)
            .stroke_join(StrokeJoin::Round)

        Path(leaf)
            .fill(LinearGradient::bottom().stops([(0.0, rgb(0xffc53d)), (1.0, rgb(0xe54d2e))]))
            .stroke(rgb(0x1c2024))
            .stroke_width(4.0)
            .stroke_join(StrokeJoin::Round)
    }
        .padding(16)
        .gap(32)
        .background(rgb(0xffffff))
}
