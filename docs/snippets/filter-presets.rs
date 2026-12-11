let freedo = "<freedo.png>";
let filters = [
    ("none", Filter::default()),
    ("blur(3)", Filter::blur(3.0)),
    ("grayscale(1)", Filter::grayscale(1.0)),
    ("sepia(1)", Filter::sepia(1.0)),
    ("saturate(3)", Filter::saturate(3.0)),
    ("hue_rotate(180)", Filter::hue_rotate(180.0)),
    ("invert(1)", Filter::invert(1.0)),
    ("opacity(0.5)", Filter::opacity(0.5)),
    ("brightness(1.5)", Filter::brightness(1.5)),
    ("contrast(2)", Filter::contrast(2.0)),
    ("posterize(3)", Filter::posterize(3)),
    ("drop_shadow", Filter::drop_shadow(0.0, 4.0, 4.0, rgba(0x21201c66))),
];

decal! {
    Row {
        for (label, filter) in filters {
            Column {
                Image(freedo, 90.0, 90.0).fx(filter)
                Text(label)
            }
                .width(128)
                .gap(8)
                .align_items(AlignItems::Center)
        }
    }
        .width(128 * 3 + 12 * 2 + 16 * 2)
        .padding(16)
        .gap((12, 32))
        .flex_wrap(FlexWrap::Wrap)
        .font_family("IBM Plex Mono")
        .font_size(14.0)
        .background(rgb(0xffffff))
}
