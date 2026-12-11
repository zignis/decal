decal! {
    Row {
        Text(text!(
            "mix ",
            ("bold", { weight: FontWeight::Bold }),
            ", ",
            ("colored", { color: rgb(0xff0000) }),
            ", and ",
            ("mono", { family: "IBM Plex Mono".to_string(), size: 19.0 }),
            " spans."
        ))
    }
        .padding(16)
        .font_size(20.0)
        .background(rgb(0xffffff))
}
