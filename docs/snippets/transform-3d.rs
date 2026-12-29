let transforms = [
    Transform::new(),
    Transform::new().rotate_x(60.0),
    Transform::new().rotate_y(60.0),
    Transform::new().rotate_y(45.0).rotate_x(-30.0),
];

decal! {
    Row {
        for transform in transforms {
            Column {
                Text("Aa").font_size(32.0).color(rgb(0xffffff))
            }
                .size(96)
                .padding(12)
                .transform(transform)
                .background(rgb(0x8b8d98))
        }
    }
        .padding(16)
        .gap(24)
        .background(rgb(0xffffff))
}
