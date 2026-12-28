use crate::{
    layout::{
        BASE_FONT_SIZE,
        BASE_LINE_HEIGHT,
        BASE_TAB_SIZE,
        FontRegistry,
        TextMeta,
        Typography,
        tabs::expand_tabs,
    },
    primitives::{
        FontStyle,
        FontWeight,
    },
};
use cosmic_text::{
    Attrs,
    Buffer,
    CacheKeyFlags,
    Family,
    Metrics,
    Shaping,
    Weight,
};
use taffy::prelude::*;

/// The shaped text of a text node.
#[derive(Debug)]
pub(crate) struct TextLayout {
    pub(crate) buffer: Buffer,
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
        let mut visible = Vec::with_capacity(meta.spans.len());

        for (idx, span) in meta.spans.iter().enumerate() {
            if !span.hidden {
                let family = fonts.resolve_text_family(span.typography.family.as_deref());
                visible.push((idx, span, family));
            }
        }

        let root_family = fonts.resolve_text_family(typography.family.as_deref());
        let mut spans = Vec::with_capacity(visible.len());

        for (idx, span, family) in &visible {
            let attrs = text_attrs(&span.typography, family, fonts);
            spans.push((span.content.as_str(), attrs.metadata(*idx)));
        }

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

        let tab_size = typography.tab_size.unwrap_or(BASE_TAB_SIZE);
        let font_size = buffer.metrics().font_size;

        for line in &mut buffer.lines {
            expand_tabs(line, tab_size, font_size, &mut fonts.system);
        }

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

/// Returns the metrics of text with the given typography.
fn text_metrics(tp: &Typography) -> Metrics {
    Metrics {
        font_size: tp.size.unwrap_or(BASE_FONT_SIZE),
        // cosmic-text needs a line height above zero
        line_height: tp
            .line_height
            .unwrap_or(BASE_LINE_HEIGHT)
            .max(f32::MIN_POSITIVE),
    }
}

/// Converts a [`Typography`] value into [`cosmic-text`] shaping attributes.
///
/// `family` is the resolved font family of the text.
fn text_attrs<'a>(tp: &Typography, family: &'a str, fonts: &mut FontRegistry) -> Attrs<'a> {
    let style = tp.style.unwrap_or(FontStyle::Normal).into();
    let mut weight: Weight = tp.weight.unwrap_or(FontWeight::Normal).into();

    let family = match family {
        "sans-serif" => Family::SansSerif,
        "serif" => Family::Serif,
        "mono" | "monospace" => Family::Monospace,
        name => {
            // a font of family is only used with an available weight
            weight = Weight(fonts.match_weight(name, style, weight.0));
            Family::Name(name)
        }
    };

    let mut attrs = Attrs::new()
        .family(family)
        .metrics(text_metrics(tp))
        .style(style)
        .weight(weight)
        // hinting fits outlines to the pixels of a single size
        .cache_key_flags(CacheKeyFlags::DISABLE_HINTING);

    if let Some(letter_spacing) = tp.letter_spacing {
        attrs = attrs.letter_spacing(letter_spacing);
    }

    if let Some(features) = &tp.features {
        attrs = attrs.font_features(features.into());
    }

    attrs
}
