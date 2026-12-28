//! Fill primitives for nodes.

mod blend_mode;
mod border_style;
mod color;
mod color_interpolation;
mod cross_origin;
mod fill_rule;
mod gradient_settings;
mod gradient_units;
mod image_paint;
mod linear_gradient;
mod paint;
mod paint_stack;
mod paint_transform;
mod pattern;
mod pattern_content_units;
mod pattern_units;
mod radial_gradient;
mod spread_method;
mod stop;
mod stroke_cap;
mod stroke_join;

pub use blend_mode::*;
pub use border_style::*;
pub use color::*;
pub use color_interpolation::*;
pub use cross_origin::*;
pub use fill_rule::*;
pub use gradient_units::*;
pub use image_paint::*;
pub use linear_gradient::*;
pub use paint::*;
pub use paint_stack::*;
pub use paint_transform::*;
pub use pattern::*;
pub use pattern_content_units::*;
pub use pattern_units::*;
pub use radial_gradient::*;
pub use spread_method::*;
pub use stop::*;
pub use stroke_cap::*;
pub use stroke_join::*;

#[cfg(feature = "helpers")]
pub use color::helpers::*;
