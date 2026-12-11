decal! {
    Column {
        Text("words wrap at word boundaries by default").width(200)
        Text("this line never wraps, even when it is too long...")
            .width(200)
            .text_wrap(TextWrap::None)
    }
        .width(260)
        .padding(16)
        .gap(16)
        .overflow_hidden()
        .background(rgb(0xffffff))
}
