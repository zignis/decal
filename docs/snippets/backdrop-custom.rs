let freedo = "<freedo.png>";

let glass = Filter::new(|ctx| {
    // source graphic is everything behind the Block
    let blurred = ctx.gaussian_blur(ctx.source_graphic()).std_deviation(5.0);

    ctx.color_matrix(blurred).saturate(2.5);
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
