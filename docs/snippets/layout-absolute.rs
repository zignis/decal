decal! {
    Row {
        Block {}.size((240, 120)).background(rgb(0x3e63dd))

        Row {
            Text("DECAL")
        }
            .position(Position::Absolute)
            .margin((12, 0, 0, 170))
            .padding((2, 8))
            .font_size(14.0)
            .font_weight(FontWeight::Bold)
            .background(rgb(0xbdee63))
    }
        .padding(16)
        .background(rgb(0xffffff))
}
