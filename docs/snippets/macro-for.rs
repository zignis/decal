let colors = [0xe5484d, 0xef5f00, 0xab6400, 0x30a46c, 0x12a594, 0x3e63dd, 0x6e56cf, 0xd6409f];

decal! {
    Row {
        for color in colors {
            Block {}.size(48).background(rgb(color))
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
