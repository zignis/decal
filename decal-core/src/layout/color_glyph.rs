use crate::{
    layout::{
        Bounds,
        GlyphPath,
    },
    primitives::Color,
};
use cosmic_text::{
    CacheKey,
    CacheKeyFlags,
    FontSystem,
};
use swash::{
    ColorPalette,
    Tag,
    scale::{
        ScaleContext,
        outline::Outline,
    },
};
use zeno::{
    Angle,
    PathData,
    Transform,
};

/// The variation axis of font weights.
const WEIGHT_AXIS: Tag = Tag::from_be_bytes(*b"wght");
/// The slant of glyphs drawn with a synthesized italic style.
const FAKE_ITALIC_DEGREES: f32 = 14.0;

/// A layer of a [`ColorGlyph`].
#[derive(Debug)]
pub(crate) struct ColorLayer {
    /// The outline of the layer.
    pub(crate) path: GlyphPath,
    /// The color of the layer (`None` to use the color of the text).
    pub(crate) color: Option<Color>,
}

/// A color glyph composed of layered outlines filled with a color from the
/// palette of the font (`COLRv0` format).
#[derive(Debug)]
pub(crate) struct ColorGlyph {
    /// The layers from bottom to top.
    layers: Vec<ColorLayer>,
}

impl ColorGlyph {
    /// Builds the color layers of a glyph.
    ///
    /// Returns `None` if the glyph has no color layers.
    pub(crate) fn scale(
        font_system: &mut FontSystem,
        context: &mut ScaleContext,
        cache_key: CacheKey,
    ) -> Option<Self> {
        let font = font_system.get_font(cache_key.font_id, cache_key.font_weight)?;
        let font = font.as_swash();
        let size = f32::from_bits(cache_key.font_size_bits);

        // same setting is used by `cosmic-text` for plain glyph outlines
        let mut builder = context
            .builder(font)
            .size(size)
            .hint(!cache_key.flags.contains(CacheKeyFlags::DISABLE_HINTING));

        if let Some(axis) = font.variations().find_by_tag(WEIGHT_AXIS) {
            let weight =
                f32::from(cache_key.font_weight.0).clamp(axis.min_value(), axis.max_value());
            builder = builder
                .normalized_coords(font.variations().normalized_coords([(WEIGHT_AXIS, weight)]));
        }

        let mut scaler = builder.build();

        if !scaler.has_color_outlines() {
            return None;
        }

        let mut outline = scaler.scale_color_outline(cache_key.glyph_id)?;

        if cache_key.flags.contains(CacheKeyFlags::FAKE_ITALIC) {
            outline.transform(&Transform::skew(
                Angle::from_degrees(FAKE_ITALIC_DEGREES),
                Angle::from_degrees(0.0),
            ));
        }

        Self::from_outline(&outline, font.color_palettes().next())
    }

    /// Builds a color glyph from a layered outline.
    ///
    /// Returns `None` if no layer draws anything.
    fn from_outline(outline: &Outline, palette: Option<ColorPalette>) -> Option<Self> {
        let mut layers = Vec::with_capacity(outline.len());

        for i in 0..outline.len() {
            let Some(layer) = outline.get(i) else {
                continue;
            };

            let commands: Vec<_> = layer.path().commands().collect();

            // layers whose outline draws nothing are skipped
            let Some(path) = GlyphPath::new(&commands) else {
                continue;
            };

            let color = match (palette, layer.color_index()) {
                (Some(palette), Some(index)) => Some(palette_color(palette.get(index))),
                _ => None,
            };

            layers.push(ColorLayer { path, color });
        }

        if layers.is_empty() {
            None
        } else {
            Some(Self { layers })
        }
    }

    /// Returns the layers from bottom to top.
    pub(crate) fn layers(&self) -> &[ColorLayer] {
        &self.layers
    }

    /// Returns the area covered by the layers at the given glyph origin.
    ///
    /// `y` is the baseline.
    pub(crate) fn ink(&self, x: f32, y: f32) -> Bounds {
        let mut bounds = Bounds::Empty;

        for layer in &self.layers {
            bounds = bounds.union(layer.path.ink(x, y));
        }

        bounds
    }
}

/// Converts a palette entry in RGBA to a [`Color`].
fn palette_color([red, green, blue, alpha]: [u8; 4]) -> Color {
    Color::rgba(red, green, blue, f32::from(alpha) / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_palette_colors() {
        assert_eq!(palette_color([255, 0, 0, 255]), Color::rgb(255, 0, 0));
        assert_eq!(palette_color([0, 0, 255, 51]), Color::rgba(0, 0, 255, 0.2));
    }
}
