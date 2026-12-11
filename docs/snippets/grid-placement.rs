use decal::grid::{Line, fr, line};

decal! {
    Grid {
        Block {}
            .grid_column(Line { start: line(1), end: line(3) })
            .background(rgb(0x3e63dd))
        Block {}
            .grid_row(Line { start: line(1), end: line(3) })
            .grid_column(Line { start: line(3), end: line(4) })
            .background(rgb(0x5c7c2f))
        Block {}.background(rgb(0x1f2d5c))
        Block {}.background(rgb(0x1f2d5c))
    }
        .grid_template_columns(vec![fr(1.0); 3])
        .grid_template_rows(vec![fr(1.0); 2])
        .size((360, 200))
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
