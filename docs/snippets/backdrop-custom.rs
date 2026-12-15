let freedo = "<freedo.png>";

let glass = Filter::new(|ctx| {
    let blurred = ctx
        .gaussian_blur()
        .input(FilterInput::source_graphic()) // source graphic is everything behind the Block
        .std_deviation(5.0)
        .finish();

    ctx.color_matrix().input(blurred).saturate(2.5).finish();
});

decal! {
    Column {
        Image(freedo, 200.0, 200.0)

        Block {}
            .size((200, 100))
            .margin_top(-100)
            .background(rgba(0xffffff30))
            .backdrop_fx(glass)
    }
        .padding(16)
        .background(rgb(0x000000))
}
