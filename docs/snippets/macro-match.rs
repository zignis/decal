let checks = [("build", 0), ("tests", 1), ("deploy", 2)];

decal! {
    Column {
        for (name, status) in checks {
            Row {
                match status {
                    0 => Text("✓").color(rgb(0x16a34a)),
                    1 => Text("×").color(rgb(0xdc2626)),
                    _ => Text("•").color(rgb(0x94a3b8)),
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
