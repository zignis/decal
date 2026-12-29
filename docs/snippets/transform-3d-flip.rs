decal! {
    Row {
        for angle in [0.0, 45.0, 90.0, 135.0, 180.0] {
            Column {
                Text("Aa").font_size(32.0).color(rgb(0xffffff))
            }
                .size(96)
                .padding(12)
                .transform(Transform::new().rotate_y(angle))
                .background(rgb(0x8b8d98))
        }
    }
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
