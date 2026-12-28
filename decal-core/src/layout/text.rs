use crate::{
    builders::TextSpan,
    error::TextVectorizeError,
    layout::{
        BitmapGlyph,
        Bounds,
        ColorGlyph,
        FontRegistry,
        GlyphPath,
        GlyphRun,
        RenderContext,
        Stencil,
        StencilScope,
        StencilType,
        TextLayout,
        Typography,
    },
    macros::node_properties,
    primitives::{
        Paint,
        PaintStack,
    },
    svg::{
        GlyphImage,
        Iri,
        Mask,
        ResourceIri,
        RoundRect,
        ScaledRadii,
    },
    utils::to_units,
};
use cosmic_text::{
    Buffer,
    CacheKey,
    LayoutGlyph,
};
use std::fmt::Write;
use taffy::prelude::*;

/// The ID of the glyphs missing from font.
const NOTDEF_GLYPH_ID: u16 = 0;
/// The max number of missing chars to print in a warning.
const MAX_MISSING_CHARS: usize = 32;

/// Controls which kind of glyphs are rendered during text vectorization.
#[derive(Debug, Default)]
enum GlyphRenderMode {
    /// Render all glyphs.
    #[default]
    All,
    /// Render only plain glyphs in the color of the text.
    Plain,
    /// Render only color glyphs.
    Color,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct TextMeta {
    pub(crate) spans: Vec<TextSpan>,
    pub(crate) stencil: Stencil,
}

node_properties!(TextMeta {
    Text {
        /// The paint that is masked by the text or a list of paints from
        /// bottom to top.
        "stencil" => [stencil.paint],
        /// The glyphs that are part of the mask.
        "stencil_scope" => [stencil.scope],
        /// Whether the alpha channel or the luminance of the glyphs is the
        /// mask.
        "stencil_type" => [stencil.r#type],
    }
});

impl TextMeta {
    /// Creates a new [`TextMeta`] instance.
    pub(crate) fn new(spans: Vec<TextSpan>) -> Self {
        Self {
            spans,
            ..Default::default()
        }
    }

    /// Returns the length of the text in bytes.
    pub(crate) fn text_len(&self) -> usize {
        self.spans.iter().map(|span| span.content.len()).sum()
    }

    /// Fills the unset typography of the spans from the typography of the node.
    pub(crate) fn inherit(&mut self, typography: &Typography) {
        for span in &mut self.spans {
            span.typography.cascade_from(typography);
        }
    }

    /// Sets the paint used for stencil masking.
    ///
    /// The text will be rendered into a stencil mask and the paint will be
    /// applied through that mask.
    pub(crate) fn stencil_paint(&mut self, value: PaintStack) {
        self.stencil.paint = value;
    }

    /// Sets the scope of the stencil.
    pub(crate) fn stencil_scope(&mut self, value: StencilScope) {
        self.stencil.scope = value;
    }

    /// Sets the type of the stencil.
    pub(crate) fn stencil_type(&mut self, value: StencilType) {
        self.stencil.r#type = value;
    }

    /// Renders the text node.
    ///
    /// `text` is the shaped text if any.
    /// `size` is the size of the node.
    ///
    /// Returns the bounds of the drawn glyphs.
    pub(crate) fn render<W>(
        &self,
        ctx: &mut RenderContext<W>,
        text: Option<&TextLayout>,
        size: Size<f32>,
    ) -> Result<Bounds, TextVectorizeError>
    where
        W: Write,
    {
        let Some(TextLayout { buffer, .. }) = text else {
            return Ok(Bounds::Empty);
        };

        warn_missing_chars(buffer, ctx.fonts);

        // the images of the bitmap glyphs are defined once in the doc
        let mut images = Vec::new();

        let bounds = if self.stencil.is_none() {
            self.render_text(
                ctx.out,
                ctx.fonts,
                buffer,
                GlyphRenderMode::All,
                &mut images,
            )?
        } else {
            let Size { width, height } = size;
            // color glyphs are drawn on top of the stencil instead of masking it
            let keeps_color_glyphs = matches!(self.stencil.scope, StencilScope::VectorGlyphs);
            let mask_mode = if keeps_color_glyphs {
                GlyphRenderMode::Plain
            } else {
                GlyphRenderMode::All
            };

            let mask = Mask::build(|out| {
                self.render_text(out, ctx.fonts, buffer, mask_mode, &mut images)
                    .map(|_| ())
                    .map_err(|_| std::fmt::Error)
            })?
            .r#type(self.stencil.r#type.into());

            self.render_stencil(ctx, mask.iri(), width, height)?;
            ctx.add_resource(mask.into());

            // the stencil fills the box of the node
            let mut bounds = Bounds::from_ltrb(0.0, 0.0, width, height);

            if keeps_color_glyphs {
                let color_glyphs = self.render_text(
                    ctx.out,
                    ctx.fonts,
                    buffer,
                    GlyphRenderMode::Color,
                    &mut images,
                )?;
                bounds = bounds.union(color_glyphs);
            }

            bounds
        };

        for image in images {
            ctx.add_resource(image.into());
        }

        Ok(bounds)
    }

    /// Renders glyphs according to the specified render `mode`. The images of
    /// the drawn bitmap glyphs are added to `images` as they are shared.
    ///
    /// Returns the bounds of the drawn glyphs.
    fn render_text<W>(
        &self,
        out: &mut W,
        fonts: &mut FontRegistry,
        buffer: &Buffer,
        mode: GlyphRenderMode,
        images: &mut Vec<GlyphImage>,
    ) -> Result<Bounds, TextVectorizeError>
    where
        W: Write,
    {
        let FontRegistry {
            swash_cache: cache,
            system: font_system,
            glyph_paths,
            bitmap_glyphs,
            color_glyphs,
            color_scaler,
            ..
        } = fonts;

        let skip_plain = matches!(mode, GlyphRenderMode::Color);
        let skip_color = matches!(mode, GlyphRenderMode::Plain);
        // consecutive glyphs with the same fill are written as one path
        let mut path = GlyphRun::default();
        let mut bounds = Bounds::Empty;

        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let cache_key = glyph_key(glyph);
                let x = glyph.x + glyph.font_size * glyph.x_offset;
                let y = run.line_y + glyph.y - glyph.font_size * glyph.y_offset;
                let fill = self
                    .spans
                    .get(glyph.metadata)
                    .and_then(|span| span.typography.color.as_ref());

                // color layers take precedence over the plain outline
                let color = color_glyphs.get_or_insert_with(cache_key, || {
                    ColorGlyph::scale(font_system, &mut color_scaler.0, cache_key)
                });

                if let Some(color) = color {
                    if skip_color {
                        continue;
                    }

                    for layer in color.layers() {
                        let layer_fill = layer.color.map(Paint::color);
                        path.append(
                            out,
                            layer_fill.as_ref().or(fill),
                            cache_key.font_id,
                            layer.path.is_clockwise(),
                        )?;
                        layer.path.write(out, to_units(x), to_units(y))?;
                    }

                    bounds = bounds.union(color.ink(x, y));
                    continue;
                }

                // bitmap glyphs
                let bitmap = bitmap_glyphs.get_or_try_insert_with(cache_key, || {
                    BitmapGlyph::scale(font_system, &mut color_scaler.0, cache_key)
                })?;

                // bitmap fonts can have boxes as outlines
                if let Some(bitmap) = bitmap {
                    if skip_color {
                        continue;
                    }

                    // keep the drawing order
                    path.end(out)?;
                    bitmap.write(out, x, y)?;
                    bounds = bounds.union(bitmap.ink(x, y));
                    images.push(bitmap.image().clone());
                    continue;
                }

                if skip_plain {
                    continue;
                }

                let outline = glyph_paths.get_or_insert_with(cache_key, || {
                    cache
                        .get_outline_commands_uncached(font_system, cache_key)
                        .and_then(|commands| GlyphPath::new(&commands))
                });

                if let Some(outline) = outline {
                    path.append(out, fill, cache_key.font_id, outline.is_clockwise())?;
                    outline.write(out, to_units(x), to_units(y))?;
                    bounds = bounds.union(outline.ink(x, y));
                }
            }
        }

        path.end(out)?;

        Ok(bounds)
    }

    /// Renders the stencil source using the generated text mask.
    ///
    /// `width` and `height` are the size of the text box.
    fn render_stencil<W>(
        &self,
        ctx: &mut RenderContext<W>,
        mask_iri: Iri,
        width: f32,
        height: f32,
    ) -> std::fmt::Result
    where
        W: Write,
    {
        let shape = RoundRect {
            width,
            height,
            radii: ScaledRadii::default(),
        };
        let mask_url = (mask_iri.url(),);

        self.stencil.paint.render(
            ctx,
            &shape,
            |layer, is_use_element| layer.attr_if("mask", mask_url, !is_use_element),
            |group| group.attr("mask", mask_url),
        )
    }
}

/// Returns the cache key of a glyph at any position.
fn glyph_key(glyph: &LayoutGlyph) -> CacheKey {
    let (key, ..) = CacheKey::new(
        glyph.font_id,
        glyph.glyph_id,
        glyph.font_size,
        (0.0, 0.0),
        glyph.font_weight,
        glyph.cache_key_flags,
    );

    key
}

/// Logs a warning with the chars that no loaded font has a glyph for.
fn warn_missing_chars(buffer: &Buffer, fonts: &FontRegistry) {
    // chars drawn with the `.notdef` glyph of a font
    let mut missing = Vec::new();

    for run in buffer.layout_runs() {
        for glyph in run.glyphs {
            if glyph.glyph_id == NOTDEF_GLYPH_ID {
                let chars = run.text[glyph.start..glyph.end].chars();
                for c in chars.filter(|c| !c.is_whitespace()) {
                    if !missing.contains(&c) {
                        missing.push(c);
                    }
                }
            }
        }
    }

    if !missing.is_empty() {
        fonts.warn_once(format!(
            "no loaded font has glyphs for `{}`",
            missing.iter().take(MAX_MISSING_CHARS).collect::<String>()
        ));
    }
}
