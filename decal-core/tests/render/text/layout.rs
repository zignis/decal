use super::{
    fonts::{
        monospace_fonts,
        serif_fonts,
    },
    glyph_bounds,
    vectorize_texts,
};
use decal::prelude::*;

#[test]
fn renders_text_without_line_height() {
    for line_height in [0.0, -1.0] {
        let texts = vec![Text::new("abc"), Text::new("abc").line_height(line_height)];
        let svg = vectorize_texts(serif_fonts(), texts);
        assert_eq!(svg.matches("<path").count(), 2);
    }
}

#[test]
fn places_glyphs_at_exact_positions() {
    let width = |text| glyph_bounds(monospace_fonts(), Text::new(text).font_size(13.0)).width();
    let distance = width("ll") - width("l");
    assert!((distance - 6.5).abs() < 0.001, "{distance}");
}

#[test]
fn scales_glyphs_with_the_font_size() {
    let height = |size| glyph_bounds(monospace_fonts(), Text::new("x").font_size(size)).height();
    let small = height(13.0);
    let large = height(26.0);
    // points of outlines are rounded to 1/64
    assert!((large - 2.0 * small).abs() < 0.05, "{small} {large}");
}

#[test]
fn moves_text_to_the_next_tab_stop() {
    let right = |text: Text| glyph_bounds(monospace_fonts(), text.font_size(20.0)).right();
    let check = |text: Text, expected: f32| {
        let start = right(text.clone()) - right(Text::new("l"));
        assert!((start - expected).abs() < 0.001, "{start} {text:?}");
    };

    check(Text::new("l\tl"), 80.0);
    check(Text::new("l\tl").tab_size(0), 10.0);

    for (content, expected) in [
        ("\tl", 40.0),
        ("l\tl", 40.0),
        ("lll\tl", 40.0),
        ("llll\tl", 80.0),
        ("\t\tl", 80.0),
    ] {
        check(Text::new(content).tab_size(4), expected);
    }

    // exact width of these characters is not an `f32`
    let spaced = |content| Text::new(content).tab_size(4).letter_spacing(0.1);
    check(spaced("llllllll\tl"), 144.0);
    check(spaced(&format!("{}l", "\t".repeat(20))), 960.0);

    let sizes = text! { ("l", { size: 40.0 }), "\tl" };
    check(Text::new(sizes).tab_size(4), 40.0);
}

#[test]
fn wraps_text_at_the_width_of_its_column() {
    let mut engine = Engine::new(EngineOptions::default().fonts(monospace_fonts()));

    // text fits in one line
    for block_width in [99, 100, 101] {
        let scene = decal! {
            Row {
                Column {
                    Text("abcde abcd").font_size(20.0).line_height(20.0)
                    Block {}.width(block_width).height(10)
                }
                    .width(100)
            }
        };
        let (_, size) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        assert_eq!(size.height(), 30.0, "{block_width}");
    }
}
