let modes = [
    JustifyContent::Start,
    JustifyContent::Center,
    JustifyContent::End,
    JustifyContent::SpaceBetween,
    JustifyContent::SpaceEvenly,
];

decal! {
    Column {
        for mode in modes {
            Row {
                Block {}.size(28).background(rgb(0xbdee63))
                Block {}.size(28).background(rgb(0x8da4ef))
                Block {}.size(28).background(rgb(0xabbdf9))
            }
                .width(pct(100.0))
                .padding(6)
                .justify_content(mode)
                .background(rgb(0x1f2d5c))
        }
    }
        .width(360)
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
