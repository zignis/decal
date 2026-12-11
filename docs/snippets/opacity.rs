decal! {
    Row {
        for opacity in [1.0, 0.75, 0.5, 0.25] {
            Block {}.size(64).opacity(opacity).background(rgb(0x3e63dd))
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
