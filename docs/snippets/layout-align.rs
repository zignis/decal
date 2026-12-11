let modes = [AlignItems::Start, AlignItems::Center, AlignItems::End, AlignItems::Stretch];

decal! {
    Row {
        for mode in modes {
            Row {
                Block {}.width(20).min_height(20).background(rgb(0xbdee63))
                Block {}.width(20).min_height(40).background(rgb(0x8da4ef))
                Block {}.width(20).min_height(30).background(rgb(0xabbdf9))
            }
                .height(80)
                .padding(6)
                .gap(4)
                .align_items(mode)
                .background(rgb(0x1f2d5c))
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
