decal! {
    Column {
        Row {
            Block {}.size(40).background(rgb(0x3e63dd))
            Block {}.size(40).background(rgb(0x1f2d5c)).visible(false)
            Block {}.size(40).background(rgb(0x5c7c2f))
        }
            .gap(8)

        Row {
            Block {}.size(40).background(rgb(0x3e63dd))
            Block {}.size(40).background(rgb(0x1f2d5c)).hide()
            Block {}.size(40).background(rgb(0x5c7c2f))
        }
            .gap(8)
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
