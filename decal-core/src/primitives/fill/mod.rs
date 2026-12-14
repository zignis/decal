//! Fill primitives for nodes.

mod blend_mode;
mod color;
mod color_interpolation;
mod cross_origin;
mod gradient_units;
mod linear_gradient;
mod paint;
mod paint_transform;
mod pattern;
mod pattern_content_units;
mod pattern_units;
mod radial_gradient;
mod spread_method;
mod stop;

pub use blend_mode::*;
pub use color::*;
pub use color_interpolation::*;
pub use cross_origin::*;
pub use gradient_units::*;
pub use linear_gradient::*;
pub use paint::*;
pub use paint_transform::*;
pub use pattern::*;
pub use pattern_content_units::*;
pub use pattern_units::*;
pub use radial_gradient::*;
pub use spread_method::*;
pub use stop::*;

#[cfg(feature = "helpers")]
pub use color::helpers::*;
