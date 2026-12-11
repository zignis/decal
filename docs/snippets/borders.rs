decal! {
    Row {
        Block {}
            .size(96)
            .border_width(4)
            .border(rgb(0x6e56cf))

        Block {}
            .size(96)
            .border_width((2, 8))
            .border(rgb(0xd6409f))

        Block {}
            .size(96)
            .corner_radius(24)
            .border_width(6)
            .border(LinearGradient::bottom_right().stops([
                (0.0, rgb(0x6e56cf)),
                (1.0, rgb(0xd6409f)),
            ]))
            .background(rgb(0xfaf8ff))
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
