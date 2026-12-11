let transforms = [
    Transform::new().rotate(15.0),
    Transform::new().scale(0.75),
    Transform::new().translate((0.0, 12.0)),
    Transform::new().skew_x(-15.0),
    Transform::new().rotate(45.0).scale(0.7),
];

decal! {
    Row {
        for transform in transforms {
            Block {}
                .size(64)
                .transform(transform)
                .background(rgb(0x3e63dd))
        }
    }
        .padding(16)
        .gap(24)
        .background(rgb(0xffffff))
}
