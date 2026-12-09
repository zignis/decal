use criterion::{
    criterion_group,
    criterion_main,
};

mod filters;
mod layout;
mod paint;
mod scene;
mod text;
mod utils;

criterion_group!(
    benches,
    text::bench,
    layout::bench,
    paint::bench,
    filters::bench,
    scene::bench
);

criterion_main!(benches);
