//! SVG elements and resources written to the `<defs>` of a scene.

mod border;
mod clip_path;
mod contour;
mod fragment;
mod glyph_image;
mod iri;
mod mask;
mod mask_type;
mod path;
mod resource;
mod resources;
mod round_rect;
mod scaled_radii;
mod shape;

pub(crate) use border::*;
pub(crate) use clip_path::*;
pub(crate) use contour::*;
pub(crate) use fragment::*;
pub(crate) use glyph_image::*;
pub(crate) use iri::*;
pub(crate) use mask::*;
pub(crate) use mask_type::*;
pub(crate) use path::*;
pub(crate) use resource::*;
pub(crate) use resources::*;
pub(crate) use round_rect::*;
pub(crate) use scaled_radii::*;
pub(crate) use shape::*;
