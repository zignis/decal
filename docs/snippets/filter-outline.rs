let freedo = "<freedo.png>";
let sticker = Filter::new(|ctx| {
    let thick = ctx
        .morphology()
        .input(FilterInput::source_alpha())
        .operator(MorphologyOperator::Dilate)
        .radius(6.0)
        .finish();
    let color = ctx.flood().color(rgb(0xffffff)).finish();
    let stroke = ctx
        .composite()
        .input(color)
        .input2(thick)
        .operator(CompositeOperator::r#in())
        .finish();

    ctx.merge().input(stroke).input(FilterInput::source_graphic()).finish();
});

decal! {
    Row {
        Image(freedo, 120.0, 120.0).fx(sticker)
    }
        .padding(24)
        .background(rgb(0x3e63dd))
}
