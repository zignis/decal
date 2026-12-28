use cosmic_text::{
    AttrsOwned,
    BufferLine,
    FontSystem,
    LetterSpacing,
};

/// Replaces the tabs of a line with spaces that end at the next tab stop.
pub(super) fn expand_tabs(
    line: &mut BufferLine,
    tab_size: u16,
    font_size: f32,
    fonts: &mut FontSystem,
) {
    if !line.text().contains('\t') {
        return;
    }

    let text = line.text().to_string();
    let mut attrs_list = line.attrs_list().clone();

    line.set_text(text.replace('\t', " "), line.ending(), attrs_list.clone());

    let shape = line.shape(fonts, tab_size);
    let words = shape.spans.iter().flat_map(|span| &span.words);
    let mut x = 0.0;

    for glyph in words.flat_map(|word| &word.glyphs) {
        let width = glyph.width(font_size);

        if width <= 0.0 || !text[glyph.start..].starts_with('\t') {
            x += width;
            continue;
        }

        let stop = next_stop(x, width, tab_size);
        // relative to the font size like the advance
        let extra = glyph.x_advance * ((stop - x) / width - 1.0);
        let mut attrs = AttrsOwned::new(&attrs_list.get_span(glyph.start));
        let LetterSpacing(spacing) = attrs.letter_spacing_opt.unwrap_or(LetterSpacing(0.0));
        attrs.letter_spacing_opt = Some(LetterSpacing(spacing + extra));
        attrs_list.add_span(glyph.start..glyph.end, &attrs.as_attrs());
        x = stop;
    }

    line.set_attrs_list(attrs_list);
}

/// Returns the position of the next tab stop.
fn next_stop(x: f32, space: f32, tab_size: u16) -> f32 {
    if tab_size == 0 {
        return x;
    }

    let distance = f32::from(tab_size) * space;
    let idx = ((x + space / 2.0) / distance).floor();
    (idx + 1.0) * distance
}
