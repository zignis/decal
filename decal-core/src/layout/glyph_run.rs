use crate::{
    primitives::{
        Color,
        Paint,
        PaintInner,
    },
    utils::ElementWriter,
};
use cosmic_text::fontdb::ID;
use std::fmt::Write;

const DEFAULT_COLOR: Color = Color::rgb(0, 0, 0);

/// A `<path>` SVG element of consecutive glyphs with the same fill.
#[derive(Debug, Default)]
pub(crate) struct GlyphRun {
    /// Whether a path is open.
    open: bool,
    /// The solid fill color, font and direction of the open path (if more
    /// glyphs can be appended to it).
    key: Option<(Color, ID, bool)>,
}

impl GlyphRun {
    /// Prepares a glyph to be appended to this path.
    ///
    /// # Note
    /// Glyphs of different fonts or glyphs with a gradient or a pattern fill
    /// are not merged. Neither are glyphs drawn in different directions as they
    /// would cut holes into each other where they overlap.
    pub(crate) fn append<W>(
        &mut self,
        out: &mut W,
        fill: Option<&Paint>,
        font: ID,
        clockwise: bool,
    ) -> std::fmt::Result
    where
        W: Write,
    {
        let key = match fill {
            None => Some((DEFAULT_COLOR, font, clockwise)),
            Some(Paint(PaintInner::Color(color))) => Some((*color, font, clockwise)),
            Some(_) => None,
        };

        if self.open && key.is_some() && key == self.key {
            return Ok(());
        }

        self.end(out)?;

        let element = ElementWriter::new(out, "path")?;

        match fill {
            Some(fill) => element.attr("fill", (fill,))?,
            None => element.attr("fill", (Paint::color(DEFAULT_COLOR),))?,
        };

        out.write_str(r#" d=""#)?;

        self.open = true;
        self.key = key;

        Ok(())
    }

    /// Closes the open path.
    pub(crate) fn end<W>(&mut self, out: &mut W) -> std::fmt::Result
    where
        W: Write,
    {
        if self.open {
            self.open = false;
            out.write_str(r#"" />"#)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_glyphs_of_different_directions() {
        let mut run = GlyphRun::default();
        let mut out = String::new();

        for clockwise in [true, true, false, true] {
            run.append(&mut out, None, ID::dummy(), clockwise).unwrap();
        }
        run.end(&mut out).unwrap();

        assert_eq!(out.matches("<path").count(), 3);
    }
}
