let checks = [("build", 0), ("tests", 1), ("deploy", 2)];

decal! {
    Column {
        for (name, status) in checks {
            Row {
                match status {
                    0 => Text("✓").color(rgb(0x208368)),
                    1 => Text("×").color(rgb(0xd13415)),
                    _ => Text("•").color(rgb(0x63635e)),
                }

                Text(name)
            }
                .gap(10)
        }
    }
        .padding(16)
        .gap(2)
        .font_family("IBM Plex Mono")
        .font_size(16.0)
        .background(rgb(0xffffff))
}
