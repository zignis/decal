let dots = Pattern::new(r##"<circle cx="8" cy="8" r="3" fill="#3e63dd" />"##.into())
    .pattern_units(PatternUnits::UserSpaceOnUse)
    .width(16)
    .height(16);

let stripes = Pattern::new(r##"<rect width="6" height="12" fill="#5c7c2f" />"##.into())
    .pattern_units(PatternUnits::UserSpaceOnUse)
    .width(12)
    .height(12)
    .transform(PatternTransform::new().rotate(45.0));

decal! {
    Row {
        Block {}.size(120).corner_radius(8).background(dots)
        Block {}.size(120).corner_radius(8).background(stripes)
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
