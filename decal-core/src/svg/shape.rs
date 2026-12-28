use crate::svg::{
    ScaledRadii,
    write_fill_path,
};
use std::fmt::Write;

/// A shape that can be filled with paint.
pub(crate) trait Shape {
    /// Writes the data of the path around the shape.
    fn write_path<T>(&self, out: &mut T) -> std::fmt::Result
    where
        T: Write;
}

/// A rectangle with rounded corners at the origin.
#[derive(Debug, Copy, Clone)]
pub(crate) struct RoundRect {
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) radii: ScaledRadii,
}

impl Shape for RoundRect {
    fn write_path<T>(&self, out: &mut T) -> std::fmt::Result
    where
        T: Write,
    {
        write_fill_path(out, self.width, self.height, self.radii)
    }
}
