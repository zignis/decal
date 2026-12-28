//! # Decal
//!
//! `decal` is a declarative rendering library that lets you describe scenes
//! using a Rust-native DSL and render them to SVG or PNG.
//!
//! Scene descriptions are backend-agnostic and can be serialized into vector
//! (SVG, native) or raster (PNG using [`resvg`]) output while preserving
//! layout semantics and visual fidelity.
//!
//! ## Usage
//!
//! At a high level, the flow looks like this:
//!
//! 1. Build a scene using the `decal!` macro and primitives like `Row`,
//!    `Column`, `Text`, `Image`, etc.
//! 2. Initialize an `Engine` with fonts and options.
//! 3. Render the scene to SVG (`vectorize`) or rasterize it to a bitmap
//!    (`rasterize`).
#![cfg_attr(feature = "helpers", doc = "```rust,no_run")]
#![cfg_attr(not(feature = "helpers"), doc = "```ignore")]
//! use decal::prelude::*;
//! use std::fs;
//!
//! fn main() {
//!     let mut engine = Engine::new(EngineOptions::default());
//!
//!     let scene = decal! {
//!         Block {}
//!             .size(256)
//!             .background(rgb(0xffffff))
//!     };
//!
//!     let (svg, _size) = engine
//!         .vectorize(&scene, &VectorizeOptions::default())
//!         .unwrap();
//!
//!     fs::write("./markup.svg", svg).unwrap();
//!
//!     let (pixmap, _size) = engine
//!         .rasterize(&scene, &RasterizeOptions::default())
//!         .unwrap();
//!
//!     pixmap.save_png("./render.png").unwrap();
//! }
//! ```
//! 
//! ## Fonts
//!
//! The engine does not load fonts by default, and text is not rendered until
//! fonts are loaded into its [`FontRegistry`](crate::layout::FontRegistry).
//! ```rust,no_run
//! use decal::prelude::*;
//! use std::fs;
//!
//! let fonts = FontRegistry::new()
//!     .load_font("Inconsolata", fs::read("Inconsolata.ttf").unwrap())
//!     .default_family("Inconsolata")
//!     .load_system_fonts();
//! let engine = Engine::new(EngineOptions::default().fonts(fonts));
//! ```
//! 
//! Missing fonts, font families, and glyphs are logged as warnings.
//!
//! Explore the [guide and examples](https://decal.mem.red).
//!
//! Check out the project repository for more details: <https://github.com/zignis/decal>

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::expect_used, clippy::unwrap_used)]
//
// Private
#[cfg(feature = "serde")]
mod json;
mod macros;
mod svg;
#[cfg(test)]
mod test_utils;
mod utils;
//
// Public
pub mod attributes;
pub mod builders;
pub mod capabilities;
pub mod error;
pub mod filters;
#[cfg(feature = "grid")]
pub mod grid;
pub mod layout;
pub mod prelude;
pub mod primitives;
//
// Public macros re-export
pub use decal_macros::*;
//
// Third party types re-export
pub use taffy;
pub use tiny_skia;
pub use usvg;
