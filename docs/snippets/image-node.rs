let freedo = "<freedo.png>";

decal! {
    Row {
        Image(freedo, 120.0, 120.0)
            .background(rgb(0xffffff))

        Image(freedo, 120.0, 120.0)
            .width(96)
            .height(auto())
            .background(rgb(0xffffff))

        Image(freedo, 80.0, 80.0)
            .corner_radius(pct(50.0))
            .background(rgb(0xffffff))
    }
        .padding(16)
        .gap(32)
        .align_items(AlignItems::Center)
}
