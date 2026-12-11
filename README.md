# Decal

[![Latest Version](https://img.shields.io/crates/v/decal.svg)](https://crates.io/crates/decal)
[![Rust Documentation](https://docs.rs/decal/badge.svg)](https://docs.rs/decal)

A declarative graphics rendering library that lets you describe scenes using a Rust-native DSL and render them to SVG or
PNG.

## Usage

At a high level, the flow looks like this:

1. Build a scene using the `decal!` macro and primitives like `Row`, `Column`, `Text`, `Image`, etc.
2. Initialize an `Engine` with fonts and options.
3. Render the scene to SVG (`vectorize`) or rasterize it to a bitmap (`rasterize`).

```rust
use decal::prelude::*;
use std::fs;

fn main() {
    let mut engine = Engine::new(EngineOptions::default());

    let mut scene = decal! {
        Block {}
            .size(256)
            .background(rgb(0xffffff))
    };

    let (svg, _size) = engine
        .vectorize(&mut scene, &VectorizeOptions::default())
        .unwrap();

    fs::write("./markup.svg", svg).unwrap();

    let (pixmap, _size) = engine
        .rasterize(&mut scene, &RasterizeOptions::default())
        .unwrap();

    pixmap.save_png("./render.png").unwrap();
}
```

## Fonts

The engine does not load fonts by default, and text is not rendered until fonts are loaded into its `FontRegistry`.

```rust
let fonts = FontRegistry::new()
    .load_font("Inconsolata", include_bytes!("Inconsolata.ttf"))
    .default_family("Inconsolata")
    .load_system_fonts();
let mut engine = Engine::new(EngineOptions::default().fonts(fonts));
```

Missing fonts, font families, and glyphs are logged as warnings at runtime.

Explore [examples](https://github.com/zignis/decal/tree/main/docs/examples).

## License

[MIT](https://github.com/zignis/decal/blob/main/LICENSE-MIT)
or [Apache-2.0](https://github.com/zignis/decal/blob/main/LICENSE-APACHE)

[Logo](https://www.softicons.com/web-icons/this-is-art-icons-by-svengraph/painting-icon)
by [Svengraph](http://svengraph.deviantart.com/), licensed under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).

## AI Usage Policy

See [AI Usage Disclosure](AI_POLICY.md) for details on the limited use of LLMs in `decal`.
