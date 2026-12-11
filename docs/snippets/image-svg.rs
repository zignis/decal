let star = r##"<svg width="24" height="24" viewBox="0 0 24 24">
    <path fill="#5c7c2f" d="M12 2l3 7h7l-5.5 4.5 2 7.5-6.5-4.5-6.5 4.5 2-7.5L2 9h7z" />
</svg>"##;

decal! {
    Row {
        Image(ImageSource::svg(star), 24.0, 24.0)
        Text("Star").font_weight(FontWeight::Bold)
        Text("(58 stars)").color(rgb(0x63635e))
    }
        .padding(16)
        .gap(8)
        .align_items(AlignItems::Center)
        .font_size(20.0)
        .background(rgb(0xffffff))
}
