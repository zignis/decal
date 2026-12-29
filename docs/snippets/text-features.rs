decal! {
    Column {
        Text("r & @ 0")
        Text("r & @ 0")
            .font_features([
                FontFeature::on(b"ss01"),
                FontFeature::on(b"ss03"),
                FontFeature::on(b"ss05"),
                FontFeature::on(b"zero"),
            ])
    }
        .padding(16)
        .background(rgb(0xffffff))
        .font_family("Fira Code")
        .font_size(56.0)
        .line_height(64.0)
}
