decal! {
    Row {
        Block {}
            .size(96)
            .border_width(4)
            .border(rgb(0x3e63dd))
            .border_style(BorderStyle::Dashed)

        Block {}
            .size(96)
            .border_width(6)
            .border(rgb(0x3e63dd))
            .border_style(BorderStyle::Dotted)

        Block {}
            .size(96)
            .border_width(6)
            .border(rgb(0x3e63dd))
            .border_style(BorderStyle::Double)

        Block {}
            .size(96)
            .border_width(4)
            .border(LinearGradient::bottom_right().stops([
                (0.0, rgb(0xffc53d)),
                (1.0, rgb(0xe54d2e)),
            ]))
            .border_style(BorderStyle::Dashed)
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
