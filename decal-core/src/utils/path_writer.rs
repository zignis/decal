use super::writer::Writer;
use crate::utils::FloatWriter;
use std::fmt::Write;

/// Utility writer for constructing SVG path data commands.
#[derive(Debug)]
pub(crate) struct PathWriter<'a, T>(&'a mut T)
where
    T: Write;

impl<T> FloatWriter<T> for PathWriter<'_, T>
where
    T: Write,
{
    fn out_mut(&mut self) -> &mut T {
        self.0
    }
}

impl<T> Writer<T> for PathWriter<'_, T> where T: Write {}

impl<'a, T> PathWriter<'a, T>
where
    T: Write,
{
    /// Creates a new [`PathWriter`] instance.
    pub(crate) fn new(out: &'a mut T) -> Self {
        Self(out)
    }

    /// Writes an absolute move-to command.
    pub(crate) fn move_to(&mut self, x: f32, y: f32) -> Result<&mut Self, std::fmt::Error> {
        self.char('M')?.float(x)?.space()?.float(y)?.space()
    }

    /// Writes an absolute horizontal line command.
    pub(crate) fn horizontal_to(&mut self, x: f32) -> Result<&mut Self, std::fmt::Error> {
        self.char('H')?.float(x)?.space()
    }

    /// Writes an absolute vertical line command.
    pub(crate) fn vertical_to(&mut self, y: f32) -> Result<&mut Self, std::fmt::Error> {
        self.char('V')?.float(y)?.space()
    }

    /// Writes an absolute line command.
    pub(crate) fn line_to(&mut self, x: f32, y: f32) -> Result<&mut Self, std::fmt::Error> {
        self.char('L')?.float(x)?.space()?.float(y)?.space()
    }

    /// Writes an absolute quadratic bezier curve command.
    pub(crate) fn quad_to(
        &mut self,
        x1: f32,
        y1: f32,
        x: f32,
        y: f32,
    ) -> Result<&mut Self, std::fmt::Error> {
        self.char('Q')?
            .float(x1)?
            .space()?
            .float(y1)?
            .space()?
            .float(x)?
            .space()?
            .float(y)?
            .space()
    }

    /// Writes an absolute cubic bezier curve command.
    pub(crate) fn cubic_to(
        &mut self,
        (x1, y1): (f32, f32),
        (x2, y2): (f32, f32),
        (x, y): (f32, f32),
    ) -> Result<&mut Self, std::fmt::Error> {
        self.char('C')?
            .float(x1)?
            .space()?
            .float(y1)?
            .space()?
            .float(x2)?
            .space()?
            .float(y2)?
            .space()?
            .float(x)?
            .space()?
            .float(y)?
            .space()
    }

    /// Writes an absolute arc command with fixed flags.
    pub(crate) fn arc_to(
        &mut self,
        rx: f32,
        ry: f32,
        x: f32,
        y: f32,
    ) -> Result<&mut Self, std::fmt::Error> {
        self.arc(rx, ry, " 0 0 1 ", x, y)
    }

    /// Writes an absolute arc command that turns counterclockwise.
    pub(crate) fn arc_back_to(
        &mut self,
        rx: f32,
        ry: f32,
        x: f32,
        y: f32,
    ) -> Result<&mut Self, std::fmt::Error> {
        self.arc(rx, ry, " 0 0 0 ", x, y)
    }

    /// Writes an absolute arc command with the given flags.
    fn arc(
        &mut self,
        rx: f32,
        ry: f32,
        flags: &str,
        x: f32,
        y: f32,
    ) -> Result<&mut Self, std::fmt::Error> {
        self.char('A')?
            .float(rx)?
            .space()?
            .float(ry)?
            .str(flags)?
            .float(x)?
            .space()?
            .float(y)?
            .space()
    }

    /// Writes a close-path command.
    pub(crate) fn close(&mut self) -> std::fmt::Result {
        self.char('Z').map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_path<F>(write_fn: F) -> String
    where
        F: FnOnce(&mut PathWriter<'_, String>) -> std::fmt::Result,
    {
        let mut out = String::new();
        let mut d = PathWriter::new(&mut out);
        write_fn(&mut d).unwrap();
        out
    }

    #[test]
    fn writes_move_to() {
        assert_eq!(write_path(|d| d.move_to(10.0, 15.0).map(|_| ())), "M10 15 ");
    }

    #[test]
    fn writes_horizontal_to() {
        assert_eq!(
            write_path(|d| d.horizontal_to(15.75).map(|_| ())),
            "H15.75 "
        );
    }

    #[test]
    fn writes_vertical_to() {
        assert_eq!(write_path(|d| d.vertical_to(15.75).map(|_| ())), "V15.75 ");
    }

    #[test]
    fn writes_line_to() {
        assert_eq!(write_path(|d| d.line_to(1.5, 2.0).map(|_| ())), "L1.5 2 ");
    }

    #[test]
    fn writes_quad_to() {
        assert_eq!(
            write_path(|d| d.quad_to(1.0, 2.0, 3.0, 4.0).map(|_| ())),
            "Q1 2 3 4 "
        );
    }

    #[test]
    fn writes_cubic_to() {
        assert_eq!(
            write_path(|d| d.cubic_to((1.0, 2.0), (3.0, 4.0), (5.0, 6.0)).map(|_| ())),
            "C1 2 3 4 5 6 "
        );
    }

    #[test]
    fn writes_arc_to() {
        assert_eq!(
            write_path(|d| d.arc_to(1.0, 2.0, 3.0, 4.0).map(|_| ())),
            "A1 2 0 0 1 3 4 "
        );
    }

    #[test]
    fn writes_arc_back_to() {
        assert_eq!(
            write_path(|d| d.arc_back_to(1.0, 2.0, 3.0, 4.0).map(|_| ())),
            "A1 2 0 0 0 3 4 "
        );
    }

    #[test]
    fn close_without_commands() {
        assert_eq!(write_path(|d| d.close()), "Z");
    }

    #[test]
    fn closes_with_commands() {
        assert_eq!(
            write_path(|d| d.move_to(0.0, 0.0)?.horizontal_to(10.0)?.close()),
            "M0 0 H10 Z"
        );
    }

    #[test]
    fn rounds_float_values() {
        assert_eq!(
            write_path(|d| d.move_to(1.23456, 2.000004).map(|_| ())),
            "M1.2346 2 "
        );
    }
}
