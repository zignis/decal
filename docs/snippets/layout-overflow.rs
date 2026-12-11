decal! {
    Row {
        Block {
            Block {}.size(96).corner_radius(48).background(rgb(0x3e63dd))
        }
            .size(64)
            .border_width(2)
            .border(rgb(0x1f2d5c))
            .background(rgb(0xedf2fe))

        Block {
            Block {}.size(96).corner_radius(48).background(rgb(0x3e63dd))
        }
            .size(64)
            .overflow_hidden()
            .border_width(2)
            .border(rgb(0x1f2d5c))
            .background(rgb(0xedf2fe))
    }
        .size((256, 144))
        .padding(16)
        .gap(64)
        .background(rgb(0xffffff))
}
