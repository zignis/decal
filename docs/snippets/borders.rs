decal! {
    Row {
        Block {}
            .size(96)
            .border_width(4)
            .border(rgb(0x3e63dd))

        Block {}
            .size(96)
            .border_width((2, 8))
            .border(rgb(0x5c7c2f))

        Block {}
            .size(96)
            .corner_radius(24)
            .border_width(6)
            .border(LinearGradient::bottom_right().stops([
                (0.0, rgb(0xffc53d)),
                (1.0, rgb(0xe54d2e)),
            ]))
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
