use super::vectorize_texts;
use decal::prelude::*;

pub fn serif_fonts() -> FontRegistry {
    FontRegistry::new()
        .load_font("Texturina", include_bytes!("../../fixtures/Texturina.ttf"))
        .default_family("Texturina")
}

pub fn monospace_fonts() -> FontRegistry {
    FontRegistry::new()
        .load_font(
            "Inconsolata",
            include_bytes!("../../fixtures/Inconsolata.ttf"),
        )
        .default_family("Inconsolata")
}

pub fn bitmap_fonts() -> FontRegistry {
    FontRegistry::new()
        .load_font(
            "Noto Color Emoji",
            include_bytes!("../../fixtures/NotoColorEmoji.ttf"),
        )
        .default_family("Noto Color Emoji")
}

pub fn boxed_bitmap_fonts() -> FontRegistry {
    FontRegistry::new()
        .load_font("Noto 3D", include_bytes!("../../fixtures/Noto3D.ttf"))
        .default_family("Noto 3D")
}

pub fn layered_fonts() -> FontRegistry {
    FontRegistry::new()
        .load_font("Twemoji", include_bytes!("../../fixtures/Twemoji.ttf")) //`COLRv0
        .default_family("Twemoji")
}

#[test]
fn renders_loaded_fonts_with_system_fonts() {
    let fonts = || {
        FontRegistry::new()
            .load_font("Texturina", include_bytes!("../../fixtures/Texturina.ttf"))
            .load_font(
                "Noto Sans JP",
                include_bytes!("../../fixtures/NotoSansJP.ttf"),
            )
            .default_family("Texturina")
    };

    let texts = || {
        vec![
            Text::new("abc"),
            Text::new("lmn").font_weight(FontWeight::Bold),
            Text::new("xyz").font_weight(FontWeight::Value(450)),
            Text::new("ピザ").font_family("Noto Sans JP"),
        ]
    };

    assert_eq!(
        vectorize_texts(fonts().load_system_fonts(), texts()),
        vectorize_texts(fonts(), texts())
    );
}
