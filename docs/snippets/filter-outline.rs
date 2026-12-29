let freedo = "<freedo.png>";
let sticker = Filter::new(|ctx| {
    let thick = ctx
        .morphology(ctx.source_alpha())
        .operator(MorphologyOperator::Dilate)
        .radius(6.0);
    let color = ctx.flood().color(rgb(0xffffff));
    let stroke = ctx.composite(color, thick).operator(CompositeOperator::In);

    ctx.merge((stroke, ctx.source_graphic()));
});

decal! {
    Row {
        Image(freedo, 120.0, 120.0).fx(sticker)
    }
        .padding(24)
        .background(rgb(0x3e63dd))
}
