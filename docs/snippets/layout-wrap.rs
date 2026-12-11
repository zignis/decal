decal! {
    Row {
        for i in 0..10 {
            Block {}
                .size((48 + (i % 3) * 16, 32))
                .background(rgb(0x3e63dd))
        }
    }
        .width(320)
        .padding(16)
        .gap(8)
        .flex_wrap(FlexWrap::Wrap)
        .background(rgb(0xffffff))
}
