use decal::grid::{fr, length};

decal! {
    Grid {
        for i in 0..6 {
            Block {}
                .height(48)
                .background(rgb(if i % 2 == 0 { 0x3e63dd } else { 0x1f2d5c }))
        }
    }
        .grid_template_columns(vec![length(80.0), fr(1.0), fr(2.0)])
        .width(400)
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
