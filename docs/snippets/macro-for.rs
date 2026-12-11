let colors = [0xe5484d, 0xf76b15, 0xffb224, 0x30a46c, 0x12a594, 0x0090ff, 0x6e56cf, 0xd6409f];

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
