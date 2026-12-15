use crate::{
    builders::TextSpan,
    error::TextVectorizeError,
    layout::{
        BASE_FONT_SIZE,
        BASE_LINE_HEIGHT,
        BitmapGlyph,
        Bounds,
        ColorGlyph,
        FontRegistry,
        GlyphPath,
        RenderContext,
        Stencil,
        StencilScope,
        StencilType,
        Typography,
    },
    primitives::{
        Color,
        FontStyle,
        FontWeight,
        Paint,
        PaintInner,
        PaintStack,
    },
    svg::{
        GlyphImage,
        Iri,
        Mask,
        ResourceIri,
        ScaledRadii,
        write_fill_path,
    },
    utils::{
        ElementWriter,
        to_units,
    },
};
use cosmic_text::{
    Attrs,
    Buffer,
    Family,
    Metrics,
    Shaping,
    Weight,
    fontdb::ID,
};
use std::fmt::Write;
use taffy::prelude::*;

const DEFAULT_COLOR: Color = Color::rgb(0, 0, 0);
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

#[derive(Debug, Clone, Default)]
pub(crate) struct TextMeta {
    spans: Vec<TextSpan>,
    stencil: Stencil,
}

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
        let buffer = text.map(|text| &text.buffer);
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
        buffer: Option<&Buffer>,
        mode: GlyphRenderMode,
        images: &mut Vec<GlyphImage>,
    ) -> Result<Bounds, TextVectorizeError>
    where
        W: Write,
    {
        let Some(buffer) = buffer else {
            return Ok(Bounds::Empty);
        };

        let FontRegistry {
            swash_cache: cache,
            system: font_system,
            glyph_paths,
            bitmap_glyphs,
            color_glyphs,
            color_scaler,
            ..
        } = &mut *fonts;

        let skip_plain = matches!(mode, GlyphRenderMode::Color);
        let skip_color = matches!(mode, GlyphRenderMode::Plain);
        // chars drawn with the `.notdef` glyph of a font
        let mut missing = Vec::new();
        // consecutive glyphs with the same fill are written as one path
        let mut path = GlyphRun::default();
        let mut bounds = Bounds::Empty;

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

                let physical = glyph.physical((0.0, 0.0), 1.0);
                let cache_key = physical.cache_key;
                let x = physical.x as f32;
                let y = run.line_y + physical.y as f32;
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
                        path.append(out, layer_fill.as_ref().or(fill), cache_key.font_id)?;
                        layer.path.write(out, to_units(x), to_units(y))?;
                    }

                    bounds = bounds.union(color.ink(x, y));
                    continue;
                }

                let outline = glyph_paths.get_or_insert_with(cache_key, || {
                    cache
                        .get_outline_commands_uncached(font_system, cache_key)
                        .and_then(|commands| GlyphPath::new(&commands))
                });

                if let Some(outline) = outline {
                    if skip_plain {
                        continue;
                    }

                    path.append(out, fill, cache_key.font_id)?;
                    outline.write(out, to_units(x), to_units(y))?;
                    bounds = bounds.union(outline.ink(x, y));
                } else if !skip_color {
                    // bitmap glyphs
                    let bitmap = bitmap_glyphs.get_or_try_insert_with(cache_key, || {
                        BitmapGlyph::scale(font_system, &mut color_scaler.0, cache_key)
                    })?;

                    if let Some(bitmap) = bitmap {
                        // keep the drawing order
                        path.end(out)?;

                        bitmap.write(out, x, y)?;
                        bounds = bounds.union(bitmap.ink(x, y));
                        images.push(bitmap.image().clone());
                    }
                }
            }
        }

        path.end(out)?;

        if !missing.is_empty() {
            fonts.warn_once(format!(
                "no loaded font has glyphs for `{}`",
                missing.iter().take(MAX_MISSING_CHARS).collect::<String>()
            ));
        }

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
        self.stencil.paint.render(
            ctx,
            |out| write_fill_path(out, width, height, ScaledRadii::default()),
            |out| write_fill_path(out, width, height, ScaledRadii::default()),
            |layer, is_use_element| {
                if is_use_element {
                    Ok(layer)
                } else {
                    layer.attr("mask", (format_args!("url(#{mask_iri})"),))
                }
            },
            |group| group.attr("mask", (format_args!("url(#{mask_iri})"),)),
        )
    }
}

/// The shaped text of a text node.
#[derive(Debug)]
pub(crate) struct TextLayout {
    buffer: Buffer,
    /// The size of the text when it wraps at everywhere.
    min_content: Option<Size<f32>>,
    /// The size of the text when it only wraps at line breaks.
    max_content: Option<Size<f32>>,
}

impl TextLayout {
    /// Shapes the text of a node.
    ///
    /// `typography` is the typography of the node.
    pub(crate) fn new(meta: &TextMeta, typography: &Typography, fonts: &mut FontRegistry) -> Self {
        let families = meta
            .spans
            .iter()
            .map(|span| {
                (!span.hidden).then(|| fonts.resolve_text_family(span.typography.family.as_deref()))
            })
            .collect::<Vec<_>>();

        let root_family = fonts.resolve_text_family(typography.family.as_deref());

        let spans = meta
            .spans
            .iter()
            .zip(&families)
            .enumerate()
            .filter_map(|(idx, (span, family))| {
                let attrs = text_attrs(&span.typography, family.as_deref()?, fonts);
                Some((span.content.as_str(), attrs.metadata(idx)))
            })
            .collect::<Vec<_>>();

        let root_attrs = text_attrs(typography, &root_family, fonts);

        let mut buffer = Buffer::new_empty(text_metrics(typography));
        let mut borrowed = buffer.borrow_with(&mut fonts.system);

        if let Some(wrap) = typography.wrap {
            borrowed.set_wrap(wrap.into());
        }

        if let Some(ellipsize) = typography.ellipsize {
            borrowed.set_ellipsize(ellipsize.into());
        }

        borrowed.set_rich_text(
            spans,
            &root_attrs,
            Shaping::Advanced,
            typography.align.map(Into::into),
        );

        Self {
            buffer,
            min_content: None,
            max_content: None,
        }
    }

    /// Measures the size of the text based on layout constraints.
    pub(crate) fn measure(
        &mut self,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        fonts: &mut FontRegistry,
    ) -> Size<f32> {
        if let Size {
            width: Some(width),
            height: Some(height),
        } = known_dimensions
        {
            return Size { width, height };
        }

        let buffer = &mut self.buffer;

        match (known_dimensions.width, available_space.width) {
            (Some(width), _) | (None, AvailableSpace::Definite(width)) => {
                wrap(buffer, Some(width), fonts)
            }
            (None, AvailableSpace::MinContent) => *self
                .min_content
                .get_or_insert_with(|| wrap(buffer, Some(0.0), fonts)),
            (None, AvailableSpace::MaxContent) => *self
                .max_content
                .get_or_insert_with(|| wrap(buffer, None, fonts)),
        }
    }

    /// Wraps the text at the final width of the node.
    pub(crate) fn fit(&mut self, width: f32, fonts: &mut FontRegistry) {
        wrap(&mut self.buffer, Some(width), fonts);
    }
}

/// Wraps the text of `buffer` at `width` or only at line breaks if `None`.
///
/// Returns the size of the text.
fn wrap(buffer: &mut Buffer, width: Option<f32>, fonts: &mut FontRegistry) -> Size<f32> {
    buffer.set_size(width, None);
    buffer.shape_until_scroll(&mut fonts.system, false);

    let mut width = 0.0_f32;
    let mut lines = 0;

    for run in buffer.layout_runs() {
        width = width.max(run.line_w);
        lines += 1;
    }

    Size {
        width: width.ceil(), // round up so text fits in width it was measured at
        height: lines as f32 * buffer.metrics().line_height,
    }
}

/// A `<path>` SVG element of consecutive glyphs with the same fill.
#[derive(Debug, Default)]
struct GlyphRun {
    /// Whether a path is open.
    open: bool,
    /// The solid fill color and font of the open path (if more glyphs can be
    /// appended to it).
    key: Option<(Color, ID)>,
}

impl GlyphRun {
    /// Prepares a glyph to be appended to this path.
    ///
    /// # Note
    /// Glyphs of different fonts or glyphs with a gradient or a pattern fill
    /// are not merged.
    fn append<W>(&mut self, out: &mut W, fill: Option<&Paint>, font: ID) -> std::fmt::Result
    where
        W: Write,
    {
        let key = match fill {
            None => Some((DEFAULT_COLOR, font)),
            Some(Paint(PaintInner::Color(color))) => Some((*color, font)),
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
    fn end<W>(&mut self, out: &mut W) -> std::fmt::Result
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

/// Returns the metrics of text with the given typography.
fn text_metrics(tp: &Typography) -> Metrics {
    Metrics {
        font_size: tp.size.unwrap_or(BASE_FONT_SIZE),
        line_height: tp.line_height.unwrap_or(BASE_LINE_HEIGHT),
    }
}

/// Converts a [`Typography`] value into [`cosmic-text`] shaping attributes.
///
/// `family` is the resolved font family of the text.
fn text_attrs<'a>(tp: &Typography, family: &'a str, fonts: &mut FontRegistry) -> Attrs<'a> {
    let mut weight: Weight = tp.weight.unwrap_or(FontWeight::Normal).into();

    let family = match family {
        "sans-serif" => Family::SansSerif,
        "serif" => Family::Serif,
        "mono" | "monospace" => Family::Monospace,
        name => {
            // a font of family is only used with an available weight
            weight = Weight(fonts.match_weight(name, weight.0));
            Family::Name(name)
        }
    };

    let mut attrs = Attrs::new()
        .family(family)
        .metrics(text_metrics(tp))
        .style(tp.style.unwrap_or(FontStyle::Normal).into())
        .weight(weight);

    if let Some(letter_spacing) = tp.letter_spacing {
        attrs = attrs.letter_spacing(letter_spacing);
    }

    attrs
}
