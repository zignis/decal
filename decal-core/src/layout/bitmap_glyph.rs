use crate::{
    layout::Bounds,
    svg::{
        GlyphImage,
        ResourceIri,
        write_use,
    },
    utils::encode_image,
};
use cosmic_text::{
    CacheKey,
    FontSystem,
};
use png::EncodingError;
use std::fmt::Write;
use swash::scale::{
    Render,
    ScaleContext,
    Source,
    StrikeWith,
    image::{
        Content,
        Image,
    },
};

/// The minimum size of an embedded bitmap (relative to the size it is drawn
/// at).
const BITMAP_DENSITY: f32 = 2.0;

/// A color bitmap glyph.
///
/// # Note
///
/// The image is taken from a bitmap strike of the font at its own resolution,
/// encoded once, and written at any given position and size as a reference to
/// its [`GlyphImage`] def.
#[derive(Debug, Clone)]
pub(crate) struct BitmapGlyph {
    /// The image shared by all occurrences of the glyph.
    image: GlyphImage,
    /// The scale from the image pixels to the drawn size.
    scale: f32,
    /// The offset of the top left corner of the drawn image from the glyph
    /// origin (y pointing down).
    left: f32,
    top: f32,
    /// The drawn size of the image.
    width: f32,
    height: f32,
}

impl BitmapGlyph {
    /// Loads the color bitmap of a glyph from the font.
    ///
    /// Returns `None` if the font has no color bitmap for the glyph
    /// Returns an error if the image cannot be encoded as PNG
    pub(crate) fn scale(
        font_system: &mut FontSystem,
        context: &mut ScaleContext,
        cache_key: CacheKey,
    ) -> Result<Option<Self>, EncodingError> {
        let Some(font) = font_system.get_font(cache_key.font_id, cache_key.font_weight) else {
            return Ok(None);
        };

        let font = font.as_swash();
        let size = f32::from_bits(cache_key.font_size_bits);
        let glyph_id = cache_key.glyph_id;

        let strikes = font
            .color_strikes()
            .enumerate()
            .filter(|(_, strike)| strike.contains(glyph_id))
            .map(|(index, strike)| (index, strike.ppem()));

        let Some((index, ppem)) = pick_strike(strikes, size * BITMAP_DENSITY) else {
            return Ok(None);
        };

        // without a size the bitmap is loaded at the resolution of its strike
        let mut scaler = context.builder(font).build();
        let image = Render::new(&[Source::ColorBitmap(StrikeWith::Index(index as u32))])
            .render(&mut scaler, glyph_id);

        match image {
            Some(image) => Self::from_image(&image, size / f32::from(ppem)),
            None => Ok(None),
        }
    }

    /// Builds a bitmap glyph from an image.
    ///
    /// `scale` maps the image pixels to the drawn size.
    ///
    /// Returns `None` if the image is not in color
    /// Returns an error if it cannot be encoded as PNG
    fn from_image(image: &Image, scale: f32) -> Result<Option<Self>, EncodingError> {
        if image.content != Content::Color {
            return Ok(None);
        }

        let placement = image.placement;
        let png = encode_image(image)?;

        Ok(Some(Self {
            image: GlyphImage::new(&png, placement.width, placement.height),
            scale,
            left: placement.left as f32 * scale,
            top: -placement.top as f32 * scale,
            width: placement.width as f32 * scale,
            height: placement.height as f32 * scale,
        }))
    }

    /// Returns the image definition the glyph refers to.
    pub(crate) fn image(&self) -> &GlyphImage {
        &self.image
    }

    /// Writes a reference to the glyph image at the given glyph origin.
    ///
    /// `y` is the baseline.
    pub(crate) fn write<W>(&self, out: &mut W, x: f32, y: f32) -> std::fmt::Result
    where
        W: Write,
    {
        let transform = usvg::Transform::from_row(
            self.scale,
            0.0,
            0.0,
            self.scale,
            x + self.left,
            y + self.top,
        );

        write_use(out, self.image.iri(), transform)
    }

    /// Returns the area covered by the image at the given glyph origin.
    ///
    /// `y` is the baseline.
    pub(crate) fn ink(&self, x: f32, y: f32) -> Bounds {
        let left = x + self.left;
        let top = y + self.top;
        Bounds::from_ltrb(left, top, left + self.width, top + self.height)
    }
}

/// Picks the bitmap strike to load a glyph from.
///
/// `strikes` holds the index and size (pixels per em) of each strike that has
/// the glyph.
///
/// Returns the index and size of the strike or `None` if there are no strikes.
fn pick_strike<I>(strikes: I, min_ppem: f32) -> Option<(usize, u16)>
where
    I: IntoIterator<Item = (usize, u16)>,
{
    let mut best_large = None;
    let mut best_small = None;

    for strike in strikes {
        let ppem = strike.1;

        if f32::from(ppem) >= min_ppem {
            if best_large.is_none_or(|best: (usize, u16)| ppem < best.1) {
                best_large = Some(strike);
            }
        } else if best_small.is_none_or(|best: (usize, u16)| ppem > best.1) {
            best_small = Some(strike);
        }
    }

    best_large.or(best_small)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;
    use zeno::Placement;

    fn color_image() -> Image {
        Image {
            content: Content::Color,
            placement: Placement {
                left: 2,
                top: 24,
                width: 4,
                height: 2,
            },
            data: vec![255; 4 * 2 * 4],
            ..Image::default()
        }
    }

    #[test]
    fn writes_scaled_reference_at_glyph_origin() {
        let glyph = BitmapGlyph::from_image(&color_image(), 0.5)
            .unwrap()
            .unwrap();
        let mut out = String::new();
        glyph.write(&mut out, 10.0, 20.0).unwrap();

        assert_xml(
            out,
            format!(
                r##"<use href="#{}" transform="matrix(0.5 0 0 0.5 11 8)" />"##,
                glyph.image().iri()
            ),
        );
        assert_eq!(
            glyph.ink(10.0, 20.0),
            Bounds::from_ltrb(11.0, 8.0, 13.0, 9.0)
        );
    }

    #[test]
    fn skips_mask_images() {
        let mut image = color_image();
        image.content = Content::Mask;
        assert!(BitmapGlyph::from_image(&image, 1.0).unwrap().is_none());
    }

    #[test]
    fn picks_smallest_strike_large_enough() {
        let strikes = [(0, 20), (1, 40), (2, 64), (3, 160)];
        assert_eq!(pick_strike(strikes, 32.0), Some((1, 40)));
        assert_eq!(pick_strike(strikes, 40.0), Some((1, 40)));
        assert_eq!(pick_strike(strikes, 10.0), Some((0, 20)));
    }

    #[test]
    fn picks_largest_strike_if_all_are_too_small() {
        assert_eq!(pick_strike([(0, 20), (1, 109)], 300.0), Some((1, 109)));
        assert_eq!(pick_strike([], 32.0), None);
    }
}
