decal! {
    Row {
        for opacity in [1.0, 0.75, 0.5, 0.25] {
            Block {}.size(64).opacity(opacity).background(rgb(0x8b8d98))
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
