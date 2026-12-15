let stripes = LinearGradient::right()
    .units(GradientUnits::UserSpaceOnUse)
    .x2(25.5)
    .spread_method(SpreadMethod::Repeat)
    .stops([
        (0.0, rgb(0x3e63dd)),
        (0.5, rgb(0x3e63dd)),
        (0.5, rgb(0x000000)),
        (1.0, rgb(0x000000)),
    ]);

let square = || {
    decal! {
        Block {}
            .size(96)
            .background(rgba(0xffffff3f))
            .backdrop_fx(Filter::blur(5.0))
    }
};

decal! {
    Row {
        Scene(square())

        // opacity makes this Block the backdrop root of the square
        Block {
            Scene(square())
        }
            .opacity(0.9)
    }
        .padding(16)
        .gap(18)
        .background(stripes)
}
