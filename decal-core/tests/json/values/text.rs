use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        FontWeight::Thin: Row::new().font_weight(FontWeight::Thin),
            { "type": "row", "font_weight": "thin" };
        FontWeight::ExtraLight: Row::new().font_weight(FontWeight::ExtraLight),
            { "type": "row", "font_weight": "extra_light" };
        FontWeight::Light: Row::new().font_weight(FontWeight::Light),
            { "type": "row", "font_weight": "light" };
        FontWeight::Normal: Row::new().font_weight(FontWeight::Normal),
            { "type": "row", "font_weight": "normal" };
        FontWeight::Medium: Row::new().font_weight(FontWeight::Medium),
            { "type": "row", "font_weight": "medium" };
        FontWeight::SemiBold: Row::new().font_weight(FontWeight::SemiBold),
            { "type": "row", "font_weight": "semi_bold" };
        FontWeight::Bold: Row::new().font_weight(FontWeight::Bold),
            { "type": "row", "font_weight": "bold" };
        FontWeight::ExtraBold: Row::new().font_weight(FontWeight::ExtraBold),
            { "type": "row", "font_weight": "extra_bold" };
        FontWeight::Black: Row::new().font_weight(FontWeight::Black),
            { "type": "row", "font_weight": "black" };
        FontWeight::Value: Row::new().font_weight(FontWeight::Value(650)),
            { "type": "row", "font_weight": 650 };

        FontStyle::Normal: Row::new().font_style(FontStyle::Normal),
            { "type": "row", "font_style": "normal" };
        FontStyle::Italic: Row::new().font_style(FontStyle::Italic),
            { "type": "row", "font_style": "italic" };
        FontStyle::Oblique: Row::new().font_style(FontStyle::Oblique),
            { "type": "row", "font_style": "oblique" };

        TextAlign::Left: Row::new().text_align(TextAlign::Left),
            { "type": "row", "text_align": "left" };
        TextAlign::Right: Row::new().text_align(TextAlign::Right),
            { "type": "row", "text_align": "right" };
        TextAlign::Center: Row::new().text_align(TextAlign::Center),
            { "type": "row", "text_align": "center" };
        TextAlign::Justified: Row::new().text_align(TextAlign::Justified),
            { "type": "row", "text_align": "justified" };
        TextAlign::End: Row::new().text_align(TextAlign::End),
            { "type": "row", "text_align": "end" };

        TextWrap::None: Row::new().text_wrap(TextWrap::None),
            { "type": "row", "text_wrap": "none" };
        TextWrap::Glyph: Row::new().text_wrap(TextWrap::Glyph),
            { "type": "row", "text_wrap": "glyph" };
        TextWrap::Word: Row::new().text_wrap(TextWrap::Word),
            { "type": "row", "text_wrap": "word" };
        TextWrap::WordOrGlyph: Row::new().text_wrap(TextWrap::WordOrGlyph),
            { "type": "row", "text_wrap": "word_or_glyph" };

        Ellipsize::None: Row::new().ellipsize(Ellipsize::None),
            { "type": "row", "ellipsize": "none" };
        Ellipsize::Start: Row::new().ellipsize(Ellipsize::Start(1)),
            { "type": "row", "ellipsize": { "start": 1 } };
        Ellipsize::Middle: Row::new().ellipsize(Ellipsize::Middle(2)),
            { "type": "row", "ellipsize": { "middle": 2 } };
        Ellipsize::End: Row::new().ellipsize(Ellipsize::End(3)),
            { "type": "row", "ellipsize": { "end": 3 } };

        StencilScope::VectorGlyphs: Text::new("").stencil_scope(StencilScope::VectorGlyphs),
            { "type": "text", "content": "", "stencil_scope": "vector_glyphs" };
        StencilScope::AllGlyphs: Text::new("").stencil_scope(StencilScope::AllGlyphs),
            { "type": "text", "content": "", "stencil_scope": "all_glyphs" }
            => { "type": "text", "content": "" };
        StencilType::Alpha: Text::new("").stencil_type(StencilType::Alpha),
            { "type": "text", "content": "", "stencil_type": "alpha" }
            => { "type": "text", "content": "" };
        StencilType::Luminance: Text::new("").stencil_type(StencilType::Luminance),
            { "type": "text", "content": "", "stencil_type": "luminance" };
    })
}
